//! Half-frame counters and airtime deadlines.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/airtime.h`.

const HALF_BITS: u32 = 26;
const HALF_MODULUS: u32 = 1 << HALF_BITS;
const HALF_MASK: u32 = HALF_MODULUS - 1;

/// Reconstructs the epoch nearest `last` from the low 26 bits of `word`.
///
/// The upper six bits of `word` are reserved for job flags. Distances of
/// exactly half the modulus are ambiguous and resolve toward the past.
/// Counters use wrapping `u32` arithmetic.
pub fn reconstruct_half(last: u32, word: u32) -> u32 {
    let midpoint = HALF_MODULUS / 2;
    let distance = word.wrapping_sub(last).wrapping_add(midpoint) & HALF_MASK;
    last.wrapping_add(distance).wrapping_sub(midpoint)
}

/// Returns an exclusive deadline aligned to an even half-frame.
///
/// The half-frame containing renewal is included. Windows are bounded so the
/// deadline remains within the unambiguous signed half of the counter range.
pub fn airtime_deadline(half: u32, window: u32) -> Option<u32> {
    if window > (i32::MAX as u32) - 2 {
        return None;
    }
    Some(half.wrapping_add(window).wrapping_add(2) & !1)
}

/// Tests an exclusive deadline using serial-number arithmetic.
///
/// This comparison is meaningful only when the counter separation is less
/// than 2^31 half-frames; exactly 2^31 is ambiguous.
pub fn before_deadline(half: u32, deadline: u32) -> bool {
    (deadline.wrapping_sub(half) as i32) > 0
}
