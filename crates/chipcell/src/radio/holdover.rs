//! Validation of saved calibration for the fixed laboratory carrier.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/holdover.h`.

use super::startup::{BootPath, BootRecord};

/// Carrier used by the supplied laboratory waveform, in hertz.
pub const LAB_CARRIER_HZ: u32 = 2_500_000_000;
const RECORD_VERSION: u32 = 1;

/// Saved calibration values, including the source format's reserved field.
///
/// This type does not define a serialized or device storage layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Holdover {
    pub version: u32,
    pub center_hz: u32,
    pub reserved: u32,
    pub reference: BootRecord,
}

impl Holdover {
    /// Checks the record against the source experiment's fixed carrier.
    ///
    /// This does not determine the age or authenticity of a record, validate
    /// RF shielding, or authorize transmission. Validation consumes only a
    /// copy of the embedded startup marker.
    pub fn is_valid(&self) -> bool {
        let mut reference = self.reference;
        if self.version != RECORD_VERSION
            || self.center_hz != LAB_CARRIER_HZ
            || reference.consume(false, true, true) != BootPath::Transmit
        {
            return false;
        }
        let hz = f64::from(reference.offset_tenths_hz) * 0.1;
        let magnitude = if hz < 0.0 { -hz } else { hz };
        let expected_tx =
            hz * f64::from(LAB_CARRIER_HZ / 1000) / f64::from(reference.reference_khz);
        let difference = expected_tx - f64::from(reference.tx_offset_hz);
        let error = if difference < 0.0 {
            -difference
        } else {
            difference
        };
        magnitude <= f64::from(reference.reference_khz) * 0.008 + 0.05 && error <= 100.1
    }
}
