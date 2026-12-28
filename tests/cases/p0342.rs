struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0342")]
fn powers() {
    assert!(Solution::is_power_of_four(1));
    assert!(Solution::is_power_of_four(4));
    assert!(Solution::is_power_of_four(16));
    assert!(Solution::is_power_of_four(1073741824));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0342")]
fn reject_nonpowers() {
    assert!(!Solution::is_power_of_four(0));
    assert!(!Solution::is_power_of_four(-4));
    assert!(!Solution::is_power_of_four(8));
    assert!(!Solution::is_power_of_four(12));
    assert!(!Solution::is_power_of_four(i32::MAX));
}
