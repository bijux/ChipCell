use chipcell::network::ingress::{classify_handset_destination, IngressDecision};

#[test]
fn classifies_the_fixed_destination_and_incomplete_headers() {
    let mut header = [0_u8; 20];
    header[16..20].copy_from_slice(&[172, 16, 0, 2]);
    assert_eq!(classify_handset_destination(&header), IngressDecision::Drop);
    for length in 0..20 {
        assert_eq!(
            classify_handset_destination(&header[..length]),
            IngressDecision::NeedHeader
        );
    }
    for index in 16..20 {
        let mut other = header;
        other[index] ^= 1;
        assert_eq!(classify_handset_destination(&other), IngressDecision::Pass);
    }
}
