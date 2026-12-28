struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0326")]
fn powers() {
    assert!(Solution::is_power_of_three(1));
    assert!(Solution::is_power_of_three(3));
    assert!(Solution::is_power_of_three(27));
    assert!(Solution::is_power_of_three(1162261467));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0326")]
fn nonpowers() {
    assert!(!Solution::is_power_of_three(0));
    assert!(!Solution::is_power_of_three(-3));
    assert!(!Solution::is_power_of_three(45));
    assert!(!Solution::is_power_of_three(i32::MAX));
}
