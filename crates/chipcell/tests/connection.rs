use chipcell::lte::connection::{Connection, SegmentResult};
use chipcell::lte::uplink::ServiceDataUnit;

fn segment(connection: &mut Connection, channel: u8, payload: &[u8]) -> SegmentResult {
    let mut mac = [0; 7];
    mac[..payload.len()].copy_from_slice(payload);
    connection.push(
        Some(ServiceDataUnit {
            offset: 0,
            length: payload.len(),
            logical_channel: channel,
            first_amd: false,
        }),
        &mac,
    )
}

#[test]
fn raw_reassembly_handles_duplicates_gaps_and_clearing() {
    let mut c = Connection::new(true);
    assert_eq!(segment(&mut c, 1, &[0x88, 0, 1, 2]), SegmentResult::More);
    assert_eq!(
        segment(&mut c, 1, &[0x88, 0, 1, 2]),
        SegmentResult::Duplicate
    );
    assert_eq!(segment(&mut c, 1, &[0x98, 2, 3]), SegmentResult::Gap);
    assert_eq!(
        segment(&mut c, 1, &[0x90, 1, 3]),
        SegmentResult::Complete {
            nas_length: 0,
            attach: false
        }
    );
    assert_eq!(c.buffered(), &[1, 2, 3]);
    c.clear();
    assert!(c.buffered().is_empty());
    assert_eq!(
        segment(&mut c, 2, &[0x80, 0, 9]),
        SegmentResult::Complete {
            nas_length: 0,
            attach: false
        }
    );
}

#[test]
fn rejects_invalid_metadata_and_preserves_sequence() {
    let mut c = Connection::new(false);
    assert_eq!(c.push(None, &[0; 7]), SegmentResult::More);
    assert_eq!(segment(&mut c, 2, &[0x80, 0, 1]), SegmentResult::Invalid);
    assert_eq!(segment(&mut c, 1, &[0xc0, 0, 1]), SegmentResult::Invalid);
    assert_eq!(segment(&mut c, 1, &[0x98, 0, 1]), SegmentResult::Invalid);
    assert!(c.buffered().is_empty());
    assert_eq!(segment(&mut c, 1, &[0x88, 0, 1]), SegmentResult::More);
}

#[test]
fn capacity_is_bounded() {
    let mut c = Connection::new(true);
    for sequence in 0..128_u16 {
        let first = if sequence == 0 { 0x88 } else { 0x98 };
        assert_eq!(
            segment(&mut c, 1, &[first, sequence as u8, 1, 2, 3, 4]),
            SegmentResult::More
        );
    }
    assert_eq!(c.buffered().len(), 512);
    assert_eq!(segment(&mut c, 1, &[0x98, 128, 1]), SegmentResult::Limit);
}

fn setup_message(nas: &[u8]) -> Vec<u8> {
    let mut bits = Vec::new();
    let mut push = |value: u32, count: usize| {
        for shift in (0..count).rev() {
            bits.push(((value >> shift) & 1) as u8);
        }
    };
    push(4, 5);
    push(0, 2);
    push(0, 3);
    push(0, 1);
    push(0, 1);
    push(0, 3);
    if nas.len() < 128 {
        push(nas.len() as u32, 8);
    } else {
        push(0x80 | (nas.len() as u32 >> 8), 8);
        push((nas.len() & 0xff) as u32, 8);
    }
    for &byte in nas {
        push(u32::from(byte), 8);
    }
    while bits.len() % 8 != 0 {
        bits.push(0);
    }
    let mut encoded = vec![0];
    for group in bits.chunks(8) {
        encoded.push(group.iter().fold(0, |v, b| (v << 1) | b));
    }
    encoded.extend_from_slice(&[0; 4]);
    encoded
}

#[test]
fn reassembles_unaligned_setup_complete_and_extracts_nas() {
    let nas = [7, 0x41, 0, 1, 0x21, 2, 0x10, 0x20, 0, 3, 0xaa, 0xbb, 0xcc];
    let encoded = setup_message(&nas);
    let mut c = Connection::new(false);
    let count = encoded.chunks(4).len();
    for (sequence, chunk) in encoded.chunks(4).enumerate() {
        let mut payload = vec![
            0x80 | if sequence > 0 { 0x10 } else { 0 } | if sequence + 1 < count { 8 } else { 0 },
            sequence as u8,
        ];
        payload.extend_from_slice(chunk);
        let result = segment(&mut c, 1, &payload);
        if sequence + 1 == count {
            assert_eq!(
                result,
                SegmentResult::Complete {
                    nas_length: nas.len(),
                    attach: true
                }
            );
        } else {
            assert_eq!(result, SegmentResult::More);
        }
    }
    assert_eq!(c.buffered(), &nas);
}

#[test]
fn invalid_raw_segment_does_not_bind_the_channel() {
    let mut c = Connection::new(true);
    assert_eq!(segment(&mut c, 2, &[0xc0, 0, 1]), SegmentResult::Invalid);
    assert_eq!(
        segment(&mut c, 1, &[0x80, 0, 9]),
        SegmentResult::Complete {
            nas_length: 0,
            attach: false
        }
    );
    assert_eq!(c.buffered(), &[9]);
}

#[test]
fn reassembles_two_octet_nas_length() {
    let nas = [0x55; 128];
    let encoded = setup_message(&nas);
    let mut c = Connection::new(false);
    let count = encoded.chunks(4).len();
    for (sequence, chunk) in encoded.chunks(4).enumerate() {
        let mut payload = vec![
            0x80 | if sequence > 0 { 0x10 } else { 0 } | if sequence + 1 < count { 8 } else { 0 },
            sequence as u8,
        ];
        payload.extend_from_slice(chunk);
        let result = segment(&mut c, 1, &payload);
        if sequence + 1 == count {
            assert_eq!(
                result,
                SegmentResult::Complete {
                    nas_length: 128,
                    attach: false
                }
            );
        } else {
            assert_eq!(result, SegmentResult::More);
        }
    }
    assert_eq!(c.buffered(), &nas);
}

#[test]
fn raw_window_can_start_at_an_acknowledged_sequence() {
    let mut c = Connection::with_sequence(true, 37);
    assert_eq!(
        segment(&mut c, 1, &[0x80, 37, 9]),
        SegmentResult::Complete {
            nas_length: 0,
            attach: false
        }
    );
    assert_eq!(c.buffered(), &[9]);
}
