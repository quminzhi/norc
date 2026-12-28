struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0209")]
fn window_boundaries() {
    assert_eq!(Solution::min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3]), 2);
    assert_eq!(Solution::min_sub_array_len(4, vec![1, 4, 4]), 1);
    assert_eq!(Solution::min_sub_array_len(8, vec![2, 2, 2, 2]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0209")]
fn absent_or_overshoot() {
    assert_eq!(Solution::min_sub_array_len(11, vec![1, 1, 1, 1, 1]), 0);
    assert_eq!(Solution::min_sub_array_len(3, vec![5]), 1);
    assert_eq!(Solution::min_sub_array_len(8, vec![2, 5, 4, 1, 2]), 2);
    assert_eq!(Solution::min_sub_array_len(100, vec![99]), 0);
}
