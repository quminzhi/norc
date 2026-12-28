struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0016")]
fn closest_and_exact() {
    assert_eq!(Solution::three_sum_closest(vec![-1, 2, 1, -4], 1), 2);
    assert_eq!(Solution::three_sum_closest(vec![0, 0, 0], 1), 0);
    assert_eq!(Solution::three_sum_closest(vec![2, -1, 3, 7], 4), 4);
    assert_eq!(Solution::three_sum_closest(vec![1, 1, 1, 0], -100), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0016")]
fn targets_outside_range() {
    assert_eq!(Solution::three_sum_closest(vec![-10, -8, -1, -2], 0), -11);
    assert_eq!(Solution::three_sum_closest(vec![5, 1, 4, 0], 100), 10);
    assert_eq!(Solution::three_sum_closest(vec![-1000, 0, 1000], 10_000), 0);
}
