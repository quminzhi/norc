struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0276")]
fn short_fences() {
    assert_eq!(Solution::num_ways(1, 1), 1);
    assert_eq!(Solution::num_ways(1, 7), 7);
    assert_eq!(Solution::num_ways(2, 3), 9);
    assert_eq!(Solution::num_ways(3, 2), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0276")]
fn run_limit() {
    assert_eq!(Solution::num_ways(3, 1), 0);
    assert_eq!(Solution::num_ways(7, 1), 0);
    assert_eq!(Solution::num_ways(4, 2), 10);
    assert_eq!(Solution::num_ways(5, 3), 180);
}
