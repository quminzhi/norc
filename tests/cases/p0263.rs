struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0263")]
fn factors() {
    assert!(Solution::is_ugly(1));
    assert!(Solution::is_ugly(6));
    assert!(!Solution::is_ugly(14));
    assert!(Solution::is_ugly(25));
    assert!(!Solution::is_ugly(49));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0263")]
fn limits() {
    assert!(!Solution::is_ugly(0));
    assert!(!Solution::is_ugly(-6));
    assert!(!Solution::is_ugly(-2147483648));
    assert!(Solution::is_ugly(1073741824));
    assert!(!Solution::is_ugly(2147483647));
}
