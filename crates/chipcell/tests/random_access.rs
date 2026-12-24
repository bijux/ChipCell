use chipcell::lte::random_access::{encode_response, ResponseError};

#[test]
fn encodes_fixed_grant_and_boundary_values() {
    assert_eq!(encode_response(0, 0, 1), Ok([0x40, 0, 0, 0x7a, 0x0c, 0, 1]));
    assert_eq!(
        encode_response(63, 1282, 0xfff3),
        Ok([0x7f, 0x50, 0x20, 0x7a, 0x0c, 0xff, 0xf3])
    );
    assert_eq!(
        encode_response(19, 17, 0x1234),
        Ok([0x53, 0x01, 0x10, 0x7a, 0x0c, 0x12, 0x34])
    );
}

#[test]
fn rejects_inputs_outside_the_supported_profile() {
    assert_eq!(encode_response(64, 0, 1), Err(ResponseError::Preamble));
    assert_eq!(
        encode_response(0, 1283, 1),
        Err(ResponseError::TimingAdvance)
    );
    assert_eq!(
        encode_response(0, 0, 0),
        Err(ResponseError::TemporaryIdentifier)
    );
    assert_eq!(
        encode_response(0, 0, 0xfff4),
        Err(ResponseError::TemporaryIdentifier)
    );
}

#[test]
fn every_preamble_and_timing_value_round_trips_in_its_fields() {
    for preamble in 0..64 {
        for advance in 0..=1282 {
            let pdu = encode_response(preamble, advance, 0x1234).unwrap();
            assert_eq!(pdu[0], 0x40 | preamble);
            assert_eq!((u16::from(pdu[1]) << 4) | u16::from(pdu[2] >> 4), advance);
            assert_eq!(
                &pdu[2..],
                &[((advance & 15) << 4) as u8, 0x7a, 0x0c, 0x12, 0x34]
            );
        }
    }
}
