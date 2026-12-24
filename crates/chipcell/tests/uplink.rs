use chipcell::lte::uplink::{parse, BufferStatus, ServiceDataUnit, UplinkBlock};

#[test]
fn parses_sdu_and_short_buffer_report() {
    assert_eq!(
        parse(&[1, 0x80, 0, 0, 1, 2, 3]),
        Some(UplinkBlock {
            buffer_status: None,
            service_data: Some(ServiceDataUnit {
                offset: 1,
                length: 6,
                logical_channel: 1,
                first_amd: true
            }),
        })
    );
    assert_eq!(
        parse(&[29, 0x4a]),
        Some(UplinkBlock {
            buffer_status: Some(BufferStatus {
                group: 1,
                index: 10,
                data_bearer_index: 10
            }),
            service_data: None,
        })
    );
}

#[test]
fn rejects_truncated_and_unsupported_headers() {
    for block in [
        &[][..],
        &[1][..],
        &[0xc1, 0, 0][..],
        &[0x21, 0][..],
        &[1, 0][..],
    ] {
        assert_eq!(parse(block), None, "{block:?}");
    }
}
