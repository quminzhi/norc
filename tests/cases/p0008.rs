struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0008")]
fn parse_prefix_only() {
    assert_eq!(Solution::my_atoi("42".to_owned()), 42);
    assert_eq!(Solution::my_atoi("   -042".to_owned()), -42);
    assert_eq!(Solution::my_atoi("4193 with words".to_owned()), 4193);
    assert_eq!(Solution::my_atoi(" +000009".to_owned()), 9);
    assert_eq!(Solution::my_atoi("3.14159".to_owned()), 3);
    assert_eq!(Solution::my_atoi("0-1".to_owned()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0008")]
fn no_digits_after_optional_sign() {
    assert_eq!(Solution::my_atoi("".to_owned()), 0);
    assert_eq!(Solution::my_atoi("  ".to_owned()), 0);
    assert_eq!(Solution::my_atoi("+".to_owned()), 0);
    assert_eq!(Solution::my_atoi("+-12".to_owned()), 0);
    assert_eq!(Solution::my_atoi("- 5".to_owned()), 0);
    assert_eq!(Solution::my_atoi("words and 987".to_owned()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0008")]
fn clamp_without_wrapping() {
    assert_eq!(Solution::my_atoi("2147483647".to_owned()), i32::MAX);
    assert_eq!(Solution::my_atoi("2147483648".to_owned()), i32::MAX);
    assert_eq!(Solution::my_atoi("-2147483648".to_owned()), i32::MIN);
    assert_eq!(Solution::my_atoi("-2147483649".to_owned()), i32::MIN);
    assert_eq!(Solution::my_atoi("9".repeat(80)), i32::MAX);
    assert_eq!(Solution::my_atoi(format!("-{}", "9".repeat(80))), i32::MIN);
}
