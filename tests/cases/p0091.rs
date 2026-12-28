struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0091")]
fn one_and_two_digit_boundaries() {
    assert_eq!(Solution::num_decodings("1".into()), 1);
    assert_eq!(Solution::num_decodings("12".into()), 2);
    assert_eq!(Solution::num_decodings("26".into()), 2);
    assert_eq!(Solution::num_decodings("27".into()), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0091")]
fn zero_requires_a_valid_partner() {
    assert_eq!(Solution::num_decodings("0".into()), 0);
    assert_eq!(Solution::num_decodings("06".into()), 0);
    assert_eq!(Solution::num_decodings("10".into()), 1);
    assert_eq!(Solution::num_decodings("101".into()), 1);
    assert_eq!(Solution::num_decodings("100".into()), 0);
    assert_eq!(Solution::num_decodings("30".into()), 0);
    assert_eq!(Solution::num_decodings("2101".into()), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0091")]
fn overlapping_choices() {
    assert_eq!(Solution::num_decodings("226".into()), 3);
    assert_eq!(Solution::num_decodings("11106".into()), 2);
    assert_eq!(Solution::num_decodings("111111".into()), 13);
}
