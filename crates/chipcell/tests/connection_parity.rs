use chipcell::lte::connection::{Connection, SegmentResult};
use chipcell::lte::uplink::ServiceDataUnit;
use std::path::PathBuf;
use std::process::Command;

fn observe(connection: &mut Connection, channel: u8, payload: &[u8]) -> String {
    let mut mac = [0; 7];
    mac[..payload.len()].copy_from_slice(payload);
    let result = connection.push(
        Some(ServiceDataUnit {
            offset: 0,
            length: payload.len(),
            logical_channel: channel,
            first_amd: false,
        }),
        &mac,
    );
    let (code, length, attach) = match result {
        SegmentResult::More => (0, 0, false),
        SegmentResult::Duplicate => (1, 0, false),
        SegmentResult::Complete { nas_length, attach } => (2, nas_length, attach),
        SegmentResult::Invalid => (3, 0, false),
        SegmentResult::Gap => (4, 0, false),
        SegmentResult::Limit => (5, 0, false),
    };
    let mut line = format!(
        "C {code} {length} {} {}",
        u8::from(attach),
        connection.buffered().len()
    );
    for byte in connection.buffered() {
        line.push_str(&format!(" {byte:02x}"));
    }
    line
}

#[test]
fn selected_segment_sequences_match_supplied_c() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repository = root.parent().unwrap().parent().unwrap();
    let reference = root.join("tests/reference");
    let check = Command::new("python3")
        .arg(reference.join("verify.py"))
        .status()
        .unwrap();
    assert!(check.success(), "reference checksum verification failed");
    let output = repository.join("artifacts/source-parity");
    std::fs::create_dir_all(&output).unwrap();
    let executable = output.join(format!("connection-{}", std::process::id()));
    let compiled = Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into()))
        .arg("-std=c11")
        .arg("-O2")
        .arg(reference.join("connection_driver.c"))
        .arg(reference.join("original/connection.c"))
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let result = Command::new(executable).output().unwrap();
    assert!(result.status.success());
    let output = String::from_utf8(result.stdout).unwrap();
    let mut lines = output.lines();
    let mut raw = Connection::new(true);
    for payload in [
        &[0x88, 0, 1, 2][..],
        &[0x88, 0, 1, 2][..],
        &[0x98, 2, 3][..],
        &[0x90, 1, 3][..],
    ] {
        assert_eq!(lines.next(), Some(observe(&mut raw, 1, payload).as_str()));
    }
    let mut plain = Connection::new(false);
    assert_eq!(
        lines.next(),
        Some(observe(&mut plain, 1, &[0xc0, 0, 1]).as_str())
    );
    let encoded = [
        0x00, 0x20, 0x00, 0x1a, 0x0e, 0x82, 0x00, 0x02, 0x42, 0x04, 0x20, 0x40, 0x00, 0x07, 0x55,
        0x77, 0x98, 0, 0, 0, 0,
    ];
    let count = encoded.chunks(4).len();
    for (sn, chunk) in encoded.chunks(4).enumerate() {
        let mut pdu = vec![
            0x80 | if sn > 0 { 0x10 } else { 0 } | if sn + 1 < count { 8 } else { 0 },
            sn as u8,
        ];
        pdu.extend_from_slice(chunk);
        assert_eq!(
            lines.next(),
            Some(observe(&mut plain, 1, &pdu).as_str()),
            "segment {sn}"
        );
    }
    let mut rejected = Connection::new(false);
    let mut corrupt = encoded;
    corrupt[corrupt.len() - 5] |= 1;
    let count = corrupt.chunks(4).len();
    for (sn, chunk) in corrupt.chunks(4).enumerate() {
        let mut pdu = vec![
            0x80 | if sn > 0 { 0x10 } else { 0 } | if sn + 1 < count { 8 } else { 0 },
            sn as u8,
        ];
        pdu.extend_from_slice(chunk);
        let actual = observe(&mut rejected, 1, &pdu);
        let source = lines.next().unwrap();
        if sn + 1 == count {
            // The source overwrites the beginning of its buffer before rejecting
            // nonzero trailing padding. Rust preserves the reassembled bytes.
            assert!(source.starts_with("C 3 0 0 21 07 41"));
            assert!(actual.starts_with("C 3 0 0 21 00 20"));
            assert_eq!(rejected.buffered(), &corrupt);
        } else {
            assert_eq!(source, actual, "rejected segment {sn}");
        }
    }
    let mut poisoned = Connection::new(true);
    assert_eq!(
        lines.next(),
        Some(observe(&mut poisoned, 2, &[0xc0, 0, 1]).as_str())
    );
    let source = lines.next().unwrap();
    let actual = observe(&mut poisoned, 1, &[0x80, 0, 9]);
    // The source binds the invalid segment's channel; Rust binds only valid input.
    assert_eq!(source, "C 3 0 0 0");
    assert_eq!(actual, "C 2 0 0 1 09");
    let mut resumed = Connection::with_sequence(true, 37);
    assert_eq!(
        lines.next(),
        Some(observe(&mut resumed, 1, &[0x80, 37, 9]).as_str())
    );
    let mut state = 0xa56b_19d3_u32;
    for i in 0..5_000 {
        let payload: [u8; 6] = core::array::from_fn(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        });
        let mut sample = Connection::new(true);
        let actual = observe(&mut sample, (i % 3) as u8, &payload[..2 + i % 5]);
        assert_eq!(lines.next(), Some(actual.as_str()), "raw sample {i}");
    }
    assert_eq!(lines.next(), None);
}
