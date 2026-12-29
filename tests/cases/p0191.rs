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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0191")]
fn runs_shifted_away_from_the_lowest_bit() {
    for count in 2..=30 {
        for start in 1..=31 - count {
            let bits = ((1 << count) - 1) << start;
            assert_eq!(Solution::hamming_weight(bits), count, "bits {bits:b}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0191")]
fn sparse_and_dense_complements() {
    for n in [
        3_i32,
        17,
        0x0001_0203,
        0x0222_2222,
        0x4100_8888,
        0x7700_fffe,
    ] {
        let count = format!("{n:b}").matches('1').count() as i32;
        assert_eq!(Solution::hamming_weight(n), count);
        assert_eq!(Solution::hamming_weight(i32::MAX ^ n), 31 - count);
    }
}
