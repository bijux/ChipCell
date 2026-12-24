//! Pre-NAPT destination policy from the experimental Ethernet gateway.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/ip_filter.h`.

/// Decision based on the contiguous bytes available at the IPv4 input boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IngressDecision {
    /// The destination matches the fixed laboratory handset address.
    Drop,
    /// The available destination does not match that address.
    Pass,
    /// Fewer than 20 contiguous bytes are available to inspect.
    NeedHeader,
}

/// Classifies the first packet segment for the fixed laboratory handset address.
///
/// Unlike the source hook, an incomplete header is distinct from a pass. The
/// caller must gather enough bytes or reject the packet; this function does not
/// validate IPv4, free or forward a packet, or enforce its decision. It must be
/// invoked at the corresponding IPv4 input boundary before NAPT.
pub fn classify_handset_destination(first_segment: &[u8]) -> IngressDecision {
    if first_segment.len() < 20 {
        IngressDecision::NeedHeader
    } else if first_segment[16..20] == [172, 16, 0, 2] {
        IngressDecision::Drop
    } else {
        IngressDecision::Pass
    }
}
