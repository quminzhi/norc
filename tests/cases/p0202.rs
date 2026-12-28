struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0202")]
fn reach_one() {
    assert!(Solution::is_happy(1));
    assert!(Solution::is_happy(19));
    assert!(Solution::is_happy(7));
    assert!(Solution::is_happy(1000000000));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0202")]
fn cycles() {
    assert!(!Solution::is_happy(2));
    assert!(!Solution::is_happy(4));
    assert!(!Solution::is_happy(20));
    assert!(!Solution::is_happy(i32::MAX));
}
