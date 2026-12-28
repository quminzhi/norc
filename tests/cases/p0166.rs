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
