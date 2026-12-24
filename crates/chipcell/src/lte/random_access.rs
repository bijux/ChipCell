//! Random access response encoding for the original fixed laboratory grant.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/rar.h`.

/// Length in octets of the single-response MAC PDU.
pub const RESPONSE_LEN: usize = 7;

/// Input outside the supported laboratory profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResponseError {
    /// Random access preamble identifier must fit in six bits.
    Preamble,
    /// Timing advance must be at most 1282.
    TimingAdvance,
    /// Temporary identifier must be in the range 1 through 0xfff3.
    TemporaryIdentifier,
}

/// Encodes one random access response with the source experiment's fixed grant.
///
/// The grant uses three central resource blocks in a 25-block cell, MCS 0,
/// and disables hopping, uplink delay and the CQI request. This function does
/// not provide scheduling, waveform generation, or a general LTE encoder.
pub fn encode_response(
    preamble: u8,
    timing_advance: u16,
    temporary_identifier: u16,
) -> Result<[u8; RESPONSE_LEN], ResponseError> {
    if preamble >= 64 {
        return Err(ResponseError::Preamble);
    }
    if timing_advance > 1282 {
        return Err(ResponseError::TimingAdvance);
    }
    if temporary_identifier == 0 || temporary_identifier > 0xfff3 {
        return Err(ResponseError::TemporaryIdentifier);
    }
    let grant: u32 = ((25 * (3 - 1) + 11) << 9) | (3 << 2);
    Ok([
        0x40 | preamble,
        (timing_advance >> 4) as u8,
        ((timing_advance & 15) as u8) << 4 | (grant >> 16) as u8,
        (grant >> 8) as u8,
        grant as u8,
        (temporary_identifier >> 8) as u8,
        temporary_identifier as u8,
    ])
}
