struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0215")]
fn include_duplicates() {
    assert_eq!(Solution::find_kth_largest(vec![3, 2, 1, 5, 6, 4], 2), 5);
    assert_eq!(
        Solution::find_kth_largest(vec![3, 2, 3, 1, 2, 4, 5, 5, 6], 4),
        4
    );
    assert_eq!(Solution::find_kth_largest(vec![1, 1, 1], 2), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0215")]
fn extreme_ranks() {
    assert_eq!(Solution::find_kth_largest(vec![-5, -1, -3], 3), -5);
    assert_eq!(Solution::find_kth_largest(vec![3, -4, 9, 0], 1), 9);
    assert_eq!(Solution::find_kth_largest(vec![7], 1), 7);
}
