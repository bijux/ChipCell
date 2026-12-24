//! Startup record validation for the original laboratory calibration flow.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/startup.h`.

const BOOT_MAGIC: u32 = 0x4343_5031;

/// Calibration record retained across a deliberate software restart.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BootRecord {
    pub magic: u32,
    pub check: u32,
    pub reference_khz: i32,
    pub pci: i32,
    pub resource_blocks: i32,
    pub ports: i32,
    pub offset_tenths_hz: i32,
    pub spread_tenths_hz: i32,
    pub tx_offset_hz: i32,
}

/// Startup action after a record has been consumed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BootPath {
    Stop,
    Measure,
    Transmit,
    DryRun,
}

impl BootRecord {
    /// Computes the source format's accidental-corruption check.
    /// This value does not authenticate a calibration record.
    pub fn checksum(&self) -> u32 {
        let fields = [
            self.reference_khz,
            self.pci,
            self.resource_blocks,
            self.ports,
            self.offset_tenths_hz,
            self.spread_tenths_hz,
            self.tx_offset_hz,
        ];
        fields.into_iter().fold(BOOT_MAGIC, |hash, field| {
            (hash ^ field as u32).wrapping_mul(16_777_619)
        })
    }

    /// Consumes the record marker and selects the source experiment's boot path.
    ///
    /// `lab` is an input from the caller; this function does not verify RF
    /// shielding, spectrum authorization, or a hardware transmit interlock.
    /// Port and resource-block values are restricted to the values accepted
    /// by the source holdover check. Frequency offset is not qualified
    /// against a selected cell profile.
    pub fn consume(&mut self, cold: bool, restart: bool, lab: bool) -> BootPath {
        let magic = core::mem::replace(&mut self.magic, 0);
        if cold {
            return BootPath::Measure;
        }
        if !restart
            || magic != BOOT_MAGIC
            || self.check != self.checksum()
            || !(-20_000..=20_000).contains(&self.tx_offset_hz)
            || self.tx_offset_hz % 200 != 0
            || !matches!(self.reference_khz, 2_330_000 | 2_624_600)
            || !(0..=503).contains(&self.pci)
            || !matches!(self.resource_blocks, 6 | 15 | 25 | 50 | 75 | 100)
            || !matches!(self.ports, 1 | 2)
            || self.spread_tenths_hz < 0
            || self.spread_tenths_hz > self.reference_khz / 500
        {
            return BootPath::Stop;
        }
        if lab {
            BootPath::Transmit
        } else {
            BootPath::DryRun
        }
    }
}
