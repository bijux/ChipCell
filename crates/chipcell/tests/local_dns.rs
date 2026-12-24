use chipcell::network::local_dns::respond;

fn query(name: &[u8], qtype: u16, capacity: usize) -> (Vec<u8>, usize) {
    let mut buffer = vec![0; capacity];
    let mut packet = vec![0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    packet.extend_from_slice(name);
    packet.extend_from_slice(&qtype.to_be_bytes());
    packet.extend_from_slice(&[0, 1]);
    let len = packet.len();
    buffer[..len].copy_from_slice(&packet);
    (buffer, len)
}

#[test]
fn local_ipv4_response_is_authoritative_and_preserves_question() {
    let (mut packet, len) = query(b"\x08ChipCell\x04TeSt\0", 1, 64);
    let original_question = packet[12..len].to_vec();
    let end = respond(&mut packet, len).unwrap();
    assert_eq!(end, len + 16);
    assert_eq!(
        &packet[..12],
        &[0x12, 0x34, 0x85, 0, 0, 1, 0, 1, 0, 0, 0, 0]
    );
    assert_eq!(&packet[12..len], original_question);
    assert_eq!(
        &packet[len..end],
        &[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 30, 0, 4, 172, 16, 0, 1]
    );
}

#[test]
fn nonlocal_name_is_refused_and_local_other_type_has_no_answer() {
    let (mut remote, len) = query(b"\x07example\x04test\0", 1, 64);
    assert_eq!(respond(&mut remote, len), Some(len));
    assert_eq!(&remote[2..4], &[0x81, 5]);
    let (mut local, len) = query(b"\x08chipcell\x04test\0", 28, 64);
    assert_eq!(respond(&mut local, len), Some(len));
    assert_eq!(&local[2..4], &[0x85, 0]);
    assert_eq!(local[7], 0);
}

#[test]
fn rejects_truncated_or_unsupported_queries_without_mutation() {
    let (original, len) = query(b"\x08chipcell\x04test\0", 1, 64);
    for length in 0..len {
        let mut packet = original.clone();
        assert_eq!(respond(&mut packet, length), None, "length {length}");
        assert_eq!(packet, original);
    }
    let mut compressed = original.clone();
    compressed[12] = 0xc0;
    let before = compressed.clone();
    assert_eq!(respond(&mut compressed, len), None);
    assert_eq!(compressed, before);
    let mut invalid_class = original.clone();
    invalid_class[len - 1] = 2;
    let before = invalid_class.clone();
    assert_eq!(respond(&mut invalid_class, len), None);
    assert_eq!(invalid_class, before);
    let mut too_short = original[..len].to_vec();
    let before = too_short.clone();
    assert_eq!(respond(&mut too_short, len), None);
    assert_eq!(too_short, before);
    assert_eq!(respond(&mut too_short, len + 1), None);
    assert_eq!(too_short, before);
}

#[test]
fn single_byte_query_mutations_preserve_rejected_input() {
    let (original, len) = query(b"\x08chipcell\x04test\0", 1, 64);
    for index in 0..len {
        for value in 0..=u8::MAX {
            let mut packet = original.clone();
            packet[index] = value;
            let before = packet.clone();
            if respond(&mut packet, len).is_none() {
                assert_eq!(packet, before, "index {index}, value {value}");
            }
        }
    }
}
