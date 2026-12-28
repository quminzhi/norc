struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0034")]
fn runs_at_each_position() {
    assert_eq!(
        Solution::search_range(vec![5, 7, 7, 8, 8, 10], 8),
        vec![3, 4]
    );
    assert_eq!(Solution::search_range(vec![1, 1, 2], 1), vec![0, 1]);
    assert_eq!(Solution::search_range(vec![1, 2, 2], 2), vec![1, 2]);
    assert_eq!(Solution::search_range(vec![9, 9, 9, 9], 9), vec![0, 3]);
    assert_eq!(Solution::search_range(vec![0], 0), vec![0, 0]);
    assert_eq!(Solution::search_range(vec![-4, 0, 7], 0), vec![1, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0034")]
fn missing_or_empty() {
    assert_eq!(Solution::search_range(vec![], 0), vec![-1, -1]);
    assert_eq!(
        Solution::search_range(vec![5, 7, 7, 8, 8, 10], 6),
        vec![-1, -1]
    );
    assert_eq!(Solution::search_range(vec![1], 2), vec![-1, -1]);
    assert_eq!(Solution::search_range(vec![2, 3], 0), vec![-1, -1]);
}
