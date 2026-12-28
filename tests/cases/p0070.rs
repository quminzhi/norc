struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn small_stairs() {
    assert_eq!(Solution::climb_stairs(1), 1);
    assert_eq!(Solution::climb_stairs(2), 2);
    assert_eq!(Solution::climb_stairs(3), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn mixed_stride_lengths() {
    assert_eq!(Solution::climb_stairs(4), 5);
    assert_eq!(Solution::climb_stairs(5), 8);
    assert_eq!(Solution::climb_stairs(10), 89);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn large_counts() {
    assert_eq!(Solution::climb_stairs(30), 1346269);
    assert_eq!(Solution::climb_stairs(45), 1836311903);
}
