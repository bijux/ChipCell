use chipcell::network::ingress::drop_direct_to_handset;

#[test]
fn drops_only_the_fixed_destination_with_a_contiguous_header() {
    let mut header = [0_u8; 20];
    header[16..20].copy_from_slice(&[172, 16, 0, 2]);
    assert!(drop_direct_to_handset(&header));
    for length in 0..20 {
        assert!(!drop_direct_to_handset(&header[..length]));
    }
    for index in 16..20 {
        let mut other = header;
        other[index] ^= 1;
        assert!(!drop_direct_to_handset(&other));
    }
}
