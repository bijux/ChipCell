use chipcell::radio::holdover::{Holdover, LAB_CARRIER_HZ};
use chipcell::radio::startup::BootRecord;

fn valid() -> Holdover {
    let mut reference = BootRecord {
        magic: 0x4343_5031,
        check: 0,
        reference_khz: 2_330_000,
        pci: 42,
        resource_blocks: 25,
        ports: 1,
        offset_tenths_hz: 0,
        spread_tenths_hz: 10,
        tx_offset_hz: 0,
    };
    reference.check = reference.checksum();
    Holdover {
        version: 1,
        center_hz: LAB_CARRIER_HZ,
        reserved: 0,
        reference,
    }
}

#[test]
fn validates_without_consuming_saved_marker() {
    let mut h = valid();
    h.reserved = u32::MAX;
    assert!(h.is_valid());
    assert!(h.is_valid());
    assert_eq!(h.reference.magic, 0x4343_5031);
}

#[test]
fn rejects_wrong_version_carrier_or_unchecked_record() {
    let mut h = valid();
    h.version = 2;
    assert!(!h.is_valid());
    h = valid();
    h.center_hz -= 1;
    assert!(!h.is_valid());
    h = valid();
    h.reference.check ^= 1;
    assert!(!h.is_valid());
}

#[test]
fn validates_offset_and_correction_consistency() {
    let mut h = valid();
    h.reference.offset_tenths_hz = 186_400;
    h.reference.tx_offset_hz = 20_000;
    h.reference.check = h.reference.checksum();
    assert!(h.is_valid());
    h.reference.offset_tenths_hz = 186_401;
    h.reference.check = h.reference.checksum();
    assert!(!h.is_valid());
    h = valid();
    h.reference.tx_offset_hz = 200;
    h.reference.check = h.reference.checksum();
    assert!(!h.is_valid());
}
