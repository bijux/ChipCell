//! Bounded control-plane reassembly for the source laboratory profile.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/connection.c`.

use super::uplink::ServiceDataUnit;
use zeroize::{Zeroize, Zeroizing};

const CAPACITY: usize = 512;

/// Result of processing one uplink segment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SegmentResult {
    More,
    Duplicate,
    /// Reassembly completed. Raw mode reports zero NAS length.
    Complete {
        /// Length of the extracted NAS field in non-raw mode.
        nas_length: usize,
        /// Whether the NAS field has the source's Attach Request shape.
        /// This is not authentication or authorization.
        attach: bool,
    },
    Invalid,
    Gap,
    Limit,
}

/// One bounded reassembly window. Payload bytes are never formatted or logged.
pub struct Connection {
    data: Zeroizing<[u8; CAPACITY]>,
    bytes: usize,
    sequence: u16,
    logical_channel: u8,
    nas_length: Option<usize>,
    raw: bool,
}

impl Connection {
    /// Starts an empty source-compatible reassembly window.
    pub fn new(raw: bool) -> Self {
        Self::with_sequence(raw, 0)
    }

    /// Starts an empty window at a previously acknowledged sequence number.
    /// The source protocol window does not implement sequence-number wrap.
    pub fn with_sequence(raw: bool, sequence: u16) -> Self {
        Self {
            data: Zeroizing::new([0; CAPACITY]),
            bytes: 0,
            sequence,
            logical_channel: 0,
            nas_length: None,
            raw,
        }
    }

    /// Returns buffered data; after a decoded completion this is the NAS field.
    pub fn buffered(&self) -> &[u8] {
        &self.data[..self.nas_length.unwrap_or(self.bytes)]
    }

    /// Clears buffered data and sequence state, retaining the configured mode.
    /// The source caller resets the channel separately; this method resets it
    /// as part of clearing. The buffer is zeroized on clear and drop; copies
    /// made by callers or by the compiler require separate consideration.
    pub fn clear(&mut self) {
        self.data.zeroize();
        self.bytes = 0;
        self.sequence = 0;
        self.logical_channel = 0;
        self.nas_length = None;
    }

    /// Processes metadata and one fixed seven-byte MAC block.
    ///
    /// This implements only the source's unsegmented-header RLC subset. A
    /// completed NAS field remains in the buffer until the connection is cleared.
    /// Clear the connection before starting a separate reassembly window or
    /// retrying after a terminal invalid, gap, or limit result.
    pub fn push(&mut self, sdu: Option<ServiceDataUnit>, mac: &[u8; 7]) -> SegmentResult {
        let Some(sdu) = sdu else {
            return SegmentResult::More;
        };
        if sdu.logical_channel > 2 {
            return SegmentResult::Invalid;
        }
        if sdu.length == 0 {
            return SegmentResult::More;
        }
        if sdu.length < 2 || sdu.length > 6 || sdu.offset > 7 - sdu.length {
            return SegmentResult::Invalid;
        }
        let p = &mac[sdu.offset..sdu.offset + sdu.length];
        if self.raw && p[0] & 128 == 0 {
            return SegmentResult::More;
        }
        if (!self.raw && sdu.logical_channel != 1)
            || (self.logical_channel != 0 && self.logical_channel != sdu.logical_channel)
        {
            return SegmentResult::Invalid;
        }
        if sdu.length < 3 || p[0] & 0xc4 != 0x80 {
            return SegmentResult::Invalid;
        }
        let sequence = (u16::from(p[0] & 3) << 8) | u16::from(p[1]);
        if sequence < self.sequence {
            return SegmentResult::Duplicate;
        }
        if sequence != self.sequence {
            return SegmentResult::Gap;
        }
        if (p[0] & 16 != 0) != (self.bytes != 0) {
            return SegmentResult::Invalid;
        }
        let length = sdu.length - 2;
        if length > CAPACITY - self.bytes {
            return SegmentResult::Limit;
        }
        self.logical_channel = sdu.logical_channel;
        self.nas_length = None;
        self.data[self.bytes..self.bytes + length].copy_from_slice(&p[2..]);
        self.bytes += length;
        self.sequence += 1;
        if p[0] & 8 != 0 {
            return SegmentResult::More;
        }
        if self.raw {
            return SegmentResult::Complete {
                nas_length: 0,
                attach: false,
            };
        }
        match unpack(&self.data[..self.bytes]) {
            Some((nas, length, attach)) => {
                self.data[..length].copy_from_slice(&nas[..length]);
                self.nas_length = Some(length);
                SegmentResult::Complete {
                    nas_length: length,
                    attach,
                }
            }
            None => SegmentResult::Invalid,
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl Reader<'_> {
    fn take(&mut self, count: usize) -> Option<u32> {
        if count > self.bytes.len() * 8 - self.position {
            return None;
        }
        let mut value = 0;
        for _ in 0..count {
            value = (value << 1)
                | u32::from((self.bytes[self.position / 8] >> (7 - self.position % 8)) & 1);
            self.position += 1;
        }
        Some(value)
    }
    fn digits(&mut self, count: usize) -> Option<()> {
        for _ in 0..count {
            if self.take(4)? > 9 {
                return None;
            }
        }
        Some(())
    }
    fn remaining(&self) -> usize {
        self.bytes.len() * 8 - self.position
    }
}

fn attach_request(mut p: &[u8]) -> bool {
    if p.len() >= 6 && p[0] == 0x17 {
        p = &p[6..];
    }
    if p.len() < 4 || p[0] != 7 || p[1] != 0x41 {
        return false;
    }
    let mut pos = 3;
    for min in [1, 2] {
        if pos >= p.len() {
            return false;
        }
        let size = usize::from(p[pos]);
        pos += 1;
        if size < min || size > p.len() - pos {
            return false;
        }
        pos += size;
    }
    if p.len() - pos < 2 {
        return false;
    }
    let esm = usize::from(u16::from_be_bytes([p[pos], p[pos + 1]]));
    esm >= 3 && esm <= p.len() - pos - 2
}

fn unpack(data: &[u8]) -> Option<(Zeroizing<[u8; CAPACITY]>, usize, bool)> {
    if data.len() < 9 || data[0] != 0 || data[data.len() - 4..] != [0; 4] {
        return None;
    }
    let mut reader = Reader {
        bytes: &data[1..data.len() - 4],
        position: 0,
    };
    if reader.take(5)? != 4 || reader.take(2)? != 0 || reader.take(3)? != 0 {
        return None;
    }
    let registered = reader.take(1)? != 0;
    let extensions = reader.take(1)? != 0;
    if reader.take(3)? != 0 {
        return None;
    }
    if registered {
        if reader.take(1)? != 0 {
            if reader.take(1)? != 0 {
                reader.digits(3)?;
            }
            let count = 2 + reader.take(1)? as usize;
            reader.digits(count)?;
        }
        reader.take(24)?;
    }
    let mut length = reader.take(8)? as usize;
    if length & 128 != 0 {
        if length & 64 != 0 {
            return None;
        }
        length = ((length & 63) << 8) | reader.take(8)? as usize;
        if length < 128 {
            return None;
        }
    }
    if length == 0 || length > reader.remaining() / 8 || length > CAPACITY {
        return None;
    }
    let mut nas = Zeroizing::new([0; CAPACITY]);
    for byte in &mut nas[..length] {
        *byte = reader.take(8)? as u8;
    }
    let remaining = reader.remaining();
    if extensions {
        if remaining < 2 {
            return None;
        }
    } else if remaining >= 8 || reader.take(remaining)? != 0 {
        return None;
    }
    let attach = attach_request(&nas[..length]);
    Some((nas, length, attach))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_zeroes_the_owned_buffer_and_resets_metadata() {
        let mut connection = Connection::new(true);
        connection.data[0] = 0xaa;
        connection.data[CAPACITY - 1] = 0xbb;
        connection.bytes = 1;
        connection.sequence = 4;
        connection.logical_channel = 2;
        connection.clear();
        assert!(connection.data.iter().all(|byte| *byte == 0));
        assert_eq!(connection.bytes, 0);
        assert_eq!(connection.sequence, 0);
        assert_eq!(connection.logical_channel, 0);
        assert!(connection.raw);
    }
}
