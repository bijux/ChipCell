use chipcell::radio::startup::{BootPath, BootRecord};

fn valid_record() -> BootRecord {
    let mut record = BootRecord {
        magic: 0x4343_5031,
        check: 0,
        reference_khz: 2_330_000,
        pci: 42,
        resource_blocks: 25,
        ports: 1,
        offset_tenths_hz: -25,
        spread_tenths_hz: 10,
        tx_offset_hz: -200,
    };
    record.check = record.checksum();
    record
}

#[test]
fn valid_record_is_single_use_and_lab_controlled() {
    let mut lab = valid_record();
    assert_eq!(lab.checksum(), 0xf3a9_08b4);
    assert_eq!(lab.consume(false, true, true), BootPath::Transmit);
    assert_eq!(lab.consume(false, true, true), BootPath::Stop);
    let mut dry = valid_record();
    assert_eq!(dry.consume(false, true, false), BootPath::DryRun);
    assert_eq!(dry.magic, 0);
}

#[test]
fn cold_boot_always_consumes_marker_and_requests_measurement() {
    let mut record = valid_record();
    record.check ^= 1;
    assert_eq!(record.consume(true, false, true), BootPath::Measure);
    assert_eq!(record.magic, 0);
}

#[test]
fn invalid_restart_or_checksum_stops() {
    let mut record = valid_record();
    assert_eq!(record.consume(false, false, true), BootPath::Stop);
    let mut record = valid_record();
    record.pci += 1;
    assert_eq!(record.consume(false, true, true), BootPath::Stop);
}

#[test]
fn invalid_calibration_fields_stop_even_with_matching_checksum() {
    let mut cases = [valid_record(); 7];
    cases[0].reference_khz = 1;
    cases[1].pci = 504;
    cases[2].pci = -1;
    cases[3].spread_tenths_hz = -1;
    cases[4].spread_tenths_hz = 4_661;
    cases[5].tx_offset_hz = 20_200;
    cases[6].tx_offset_hz = 1;
    for mut record in cases {
        record.check = record.checksum();
        assert_eq!(record.consume(false, true, true), BootPath::Stop);
        assert_eq!(record.magic, 0);
    }
}

#[test]
fn invalid_port_or_resource_block_counts_stop() {
    let mut invalid_blocks = valid_record();
    invalid_blocks.resource_blocks = 0;
    let mut invalid_ports = valid_record();
    invalid_ports.ports = 0;
    for mut record in [invalid_blocks, invalid_ports] {
        record.check = record.checksum();
        assert_eq!(record.consume(false, true, true), BootPath::Stop);
    }
}
