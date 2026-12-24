//! Pre-NAPT destination policy from the experimental Ethernet gateway.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/ip_filter.h`.

/// Tests the first packet segment for the fixed laboratory handset address.
///
/// As in the source hook, fewer than 20 contiguous bytes do not match. This
/// function neither validates IPv4 nor frees or forwards a packet. The caller
/// must invoke it at the corresponding IPv4 input boundary before NAPT and
/// enforce the returned drop decision.
pub fn drop_direct_to_handset(first_segment: &[u8]) -> bool {
    first_segment.len() >= 20 && first_segment[16..20] == [172, 16, 0, 2]
}
