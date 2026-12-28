struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0231")]
fn powers() {
    assert!(Solution::is_power_of_two(1));
    assert!(Solution::is_power_of_two(2));
    assert!(Solution::is_power_of_two(16));
    assert!(Solution::is_power_of_two(1073741824));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0231")]
fn nonpowers() {
    assert!(!Solution::is_power_of_two(0));
    assert!(!Solution::is_power_of_two(i32::MIN));
    assert!(!Solution::is_power_of_two(-2));
    assert!(!Solution::is_power_of_two(3));
    assert!(!Solution::is_power_of_two(i32::MAX));
}
