struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0191")]
fn mixed_and_dense_patterns() {
    assert_eq!(Solution::hamming_weight(11), 3);
    assert_eq!(Solution::hamming_weight(128), 1);
    assert_eq!(Solution::hamming_weight(2_147_483_645), 30);
    assert_eq!(Solution::hamming_weight(i32::MAX), 31);
    assert_eq!(Solution::hamming_weight(0x5555_5555), 16);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0191")]
fn single_bits_and_low_runs() {
    for bit in 0..31 {
        assert_eq!(Solution::hamming_weight(1 << bit), 1);
        let low_ones = i32::MAX >> (30 - bit);
        assert_eq!(Solution::hamming_weight(low_ones), bit + 1);
    }
}
