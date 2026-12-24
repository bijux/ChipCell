//! Metadata extraction from the source experiment's uplink MAC blocks.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/first_ul.h`.

/// Buffer status report metadata; payload bytes are not retained.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BufferStatus {
    pub group: u8,
    pub index: u8,
    pub data_bearer_index: u8,
}

/// Bounds and classification of a service data unit within the supplied block.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ServiceDataUnit {
    pub offset: usize,
    pub length: usize,
    pub logical_channel: u8,
    pub first_amd: bool,
}

/// Parsed uplink metadata. No subscriber payload is copied or retained.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct UplinkBlock {
    pub buffer_status: Option<BufferStatus>,
    pub service_data: Option<ServiceDataUnit>,
}

/// Parses one uplink block using the fixed source experiment's supported subset.
///
/// Returns `None` for malformed or unsupported headers. The source's caller
/// commonly supplies seven bytes; other lengths follow the same bounded parser.
/// This is not a general LTE MAC decoder.
pub fn parse(block: &[u8]) -> Option<UplinkBlock> {
    let (mut hdr, mut control_bytes, mut bsr_at, mut bsr_size, mut length) = (0, 0, 0, 0, 0);
    let (mut logical_channel, mut has_sdu, mut has_phr) = (0, false, false);
    loop {
        if hdr + control_bytes >= block.len() {
            return None;
        }
        let header = block[hdr];
        hdr += 1;
        let id = header & 31;
        let more = header & 32 != 0;
        if header & 0xc0 != 0 {
            return None;
        }
        if id == 31 {
            if more && (hdr > 2 || control_bytes != 0 || has_sdu) {
                return None;
            }
        } else if (1..=3).contains(&id) && !has_sdu {
            has_sdu = true;
            logical_channel = id;
            if more {
                if hdr >= block.len() || block[hdr] == 0 || usize::from(block[hdr]) > block.len() {
                    return None;
                }
                length = usize::from(block[hdr]);
                hdr += 1;
            }
        } else if id == 26 && !has_phr && !has_sdu {
            has_phr = true;
            control_bytes += 1;
        } else if (28..=30).contains(&id) && bsr_size == 0 && !has_sdu {
            bsr_at = control_bytes;
            bsr_size = if id == 30 { 3 } else { 1 };
            control_bytes += bsr_size;
        } else {
            return None;
        }
        if !more {
            if hdr + control_bytes > block.len() {
                return None;
            }
            if has_sdu && length == 0 {
                length = block.len() - hdr - control_bytes;
            }
            if hdr + control_bytes + length > block.len()
                || (id != 31 && hdr + control_bytes + length != block.len())
            {
                return None;
            }
            break;
        }
    }

    let buffer_status = if bsr_size != 0 {
        let b = block[hdr + bsr_at];
        let group = if bsr_size == 3 { 0 } else { b >> 6 };
        let index = if bsr_size == 3 { b >> 2 } else { b & 63 };
        let data_bearer_index = if bsr_size == 3 {
            ((b & 3) << 4) | (block[hdr + bsr_at + 1] >> 4)
        } else if group == 1 {
            index
        } else {
            0
        };
        Some(BufferStatus {
            group,
            index,
            data_bearer_index,
        })
    } else {
        None
    };
    let service_data = if has_sdu {
        if length < 2 {
            return None;
        }
        let offset = hdr + control_bytes;
        let rlc = &block[offset..offset + length];
        Some(ServiceDataUnit {
            offset,
            length,
            logical_channel,
            first_amd: length >= 3 && (rlc[0] & 0xd7) == 0x80 && rlc[1] == 0 && rlc[2] == 0,
        })
    } else {
        None
    };
    Some(UplinkBlock {
        buffer_status,
        service_data,
    })
}
