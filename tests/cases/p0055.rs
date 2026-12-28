struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn examples() {
    assert!(Solution::can_jump(vec![2, 3, 1, 1, 4]));
    assert!(!Solution::can_jump(vec![3, 2, 1, 0, 4]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn short_and_blocked() {
    assert!(Solution::can_jump(vec![0]));
    assert!(!Solution::can_jump(vec![0, 1]));
    assert!(Solution::can_jump(vec![1, 0]));
    assert!(!Solution::can_jump(vec![1, 0, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn skip_zeroes() {
    assert!(Solution::can_jump(vec![2, 0, 2, 0, 0]));
    assert!(!Solution::can_jump(vec![2, 0, 0, 1]));
    assert!(Solution::can_jump(vec![5, 0, 0]));
}
