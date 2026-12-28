struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0325")]
fn signed_sums() {
    assert_eq!(Solution::max_sub_array_len(vec![1, -1, 5, -2, 3], 3), 4);
    assert_eq!(Solution::max_sub_array_len(vec![-2, -1, 2, 1], 1), 2);
    assert_eq!(Solution::max_sub_array_len(vec![-1, -2, -3], -5), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0325")]
fn earliest_prefix_and_absence() {
    assert_eq!(Solution::max_sub_array_len(vec![1, -1, 1, -1], 0), 4);
    assert_eq!(Solution::max_sub_array_len(vec![0, 0, 0], 0), 3);
    assert_eq!(Solution::max_sub_array_len(vec![8], 4), 0);
    assert_eq!(Solution::max_sub_array_len(vec![7], 7), 1);
}
