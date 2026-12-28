struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0390")]
fn small_counts() {
    assert_eq!(Solution::last_remaining(1), 1);
    assert_eq!(Solution::last_remaining(2), 2);
    assert_eq!(Solution::last_remaining(3), 2);
    assert_eq!(Solution::last_remaining(4), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0390")]
fn alternating_direction() {
    assert_eq!(Solution::last_remaining(6), 4);
    assert_eq!(Solution::last_remaining(8), 6);
    assert_eq!(Solution::last_remaining(9), 6);
    assert_eq!(Solution::last_remaining(24), 14);
}
