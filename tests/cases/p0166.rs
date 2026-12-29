struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0166")]
fn integers_and_finite_fractions() {
    assert_eq!(Solution::fraction_to_decimal(1, 2), "0.5");
    assert_eq!(Solution::fraction_to_decimal(8, 4), "2");
    assert_eq!(Solution::fraction_to_decimal(-50, 8), "-6.25");
    assert_eq!(Solution::fraction_to_decimal(7, -12), "-0.58(3)");
    assert_eq!(Solution::fraction_to_decimal(0, -7), "0");
    assert_eq!(Solution::fraction_to_decimal(-9, -4), "2.25");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0166")]
fn repeat_after_a_prefix() {
    assert_eq!(Solution::fraction_to_decimal(2, 3), "0.(6)");
    assert_eq!(Solution::fraction_to_decimal(1, 6), "0.1(6)");
    assert_eq!(Solution::fraction_to_decimal(1, 90), "0.0(1)");
    assert_eq!(Solution::fraction_to_decimal(4, 333), "0.(012)");
    assert_eq!(Solution::fraction_to_decimal(22, 7), "3.(142857)");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0166")]
fn absolute_value_may_exceed_i32() {
    assert_eq!(Solution::fraction_to_decimal(i32::MIN, -1), "2147483648");
    assert_eq!(Solution::fraction_to_decimal(i32::MIN, i32::MIN), "1");
    assert_eq!(
        Solution::fraction_to_decimal(1, i32::MIN),
        "-0.0000000004656612873077392578125"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0166")]
fn recurring_block_may_contain_or_follow_zeros() {
    for (n, d, expected) in [
        (1, 11, "0.(09)"),
        (1, 27, "0.(037)"),
        (1, 28, "0.03(571428)"),
        (13, 99, "0.(13)"),
        (1, 101, "0.(0099)"),
        (-1, -12, "0.08(3)"),
        (8, -3, "-2.(6)"),
        (100, 33, "3.(03)"),
        (1, 17, "0.(0588235294117647)"),
    ] {
        assert_eq!(Solution::fraction_to_decimal(n, d), expected, "{n}/{d}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0166")]
fn cancellation_can_make_the_result_finite() {
    for (n, d, expected) in [
        (3, 24, "0.125"),
        (45, -18, "-2.5"),
        (-1, 125, "-0.008"),
        (0, i32::MIN, "0"),
        (i32::MIN, 2, "-1073741824"),
        (i32::MAX, -1, "-2147483647"),
        (i32::MIN, 3, "-715827882.(6)"),
    ] {
        assert_eq!(Solution::fraction_to_decimal(n, d), expected, "{n}/{d}");
    }
}
