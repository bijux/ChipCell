use chipcell::radio::timing::{airtime_deadline, before_deadline, reconstruct_half};

#[test]
fn reconstructs_nearest_epoch_and_ignores_job_flags() {
    let mask = (1 << 26) - 1;
    let last = (1 << 26) - 2;
    assert_eq!(reconstruct_half(last, (0b101010 << 26) | 3), (1 << 26) + 3);
    assert_eq!(reconstruct_half(1 << 26, mask - 1), (1 << 26) - 2);
    assert_eq!(reconstruct_half(0, 1 << 25), 0u32.wrapping_sub(1 << 25));
    assert_eq!(reconstruct_half(u32::MAX, 0), 0);
}

#[test]
fn deadline_is_exclusive_even_and_wrap_safe() {
    assert_eq!(airtime_deadline(10, 0), Some(12));
    assert_eq!(airtime_deadline(11, 0), Some(12));
    assert_eq!(airtime_deadline(u32::MAX - 1, 2), Some(2));
    assert!(before_deadline(u32::MAX, 2));
    assert!(before_deadline(1, 2));
    assert!(!before_deadline(2, 2));
    assert!(!before_deadline(3, 2));
}

#[test]
fn rejects_windows_that_exceed_unambiguous_deadline_range() {
    assert!(airtime_deadline(1, (i32::MAX as u32) - 2).is_some());
    assert!(airtime_deadline(1, (i32::MAX as u32) - 1).is_none());
    assert!(airtime_deadline(1, u32::MAX).is_none());
}

#[test]
fn reconstruction_matches_signed_distance_reference_across_wraps() {
    const MODULUS: i64 = 1 << 26;
    let mut state = 0x9e37_79b9_u32;
    for _ in 0..10_000 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let last = state;
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let word = state;
        let observed = i64::from(word & ((1 << 26) - 1));
        let anchor = i64::from(last & ((1 << 26) - 1));
        let signed_distance = (observed - anchor + MODULUS / 2).rem_euclid(MODULUS) - MODULUS / 2;
        let expected = (i64::from(last) + signed_distance).rem_euclid(1_i64 << 32) as u32;
        assert_eq!(reconstruct_half(last, word), expected);
    }
}
