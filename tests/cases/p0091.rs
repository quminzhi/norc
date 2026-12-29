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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0091")]
fn adjacent_zeros_and_forced_separators() {
    for (digits, count) in [
        ("20", 1),
        ("230", 0),
        ("2610", 2),
        ("101020", 1),
        ("10100", 0),
        ("3012", 0),
        ("21020", 1),
        ("1110111", 6),
        ("2627", 2),
        ("2726", 2),
    ] {
        assert_eq!(Solution::num_decodings(digits.into()), count, "{digits}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0091")]
fn long_prefixes_with_small_or_zero_final_counts() {
    assert_eq!(Solution::num_decodings("1".repeat(45)), 1_836_311_903);
    assert_eq!(Solution::num_decodings("10".repeat(50)), 1);
    assert_eq!(Solution::num_decodings("37".repeat(50)), 1);
    // Intermediate counts may exceed i32 even though the entire input cannot decode.
    assert_eq!(Solution::num_decodings("1".repeat(98) + "00"), 0);
    assert_eq!(Solution::num_decodings("0".to_owned() + &"1".repeat(99)), 0);
}
