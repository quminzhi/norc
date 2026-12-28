struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0378")]
fn mixed_rows() {
    assert_eq!(
        Solution::kth_smallest(vec![vec![1, 5, 9], vec![10, 11, 13], vec![12, 13, 15]], 8),
        13
    );
    assert_eq!(Solution::kth_smallest(vec![vec![1, 3], vec![2, 4]], 2), 2);
    assert_eq!(
        Solution::kth_smallest(vec![vec![-9, -5], vec![-8, -2]], 3),
        -5
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0378")]
fn ties_and_endpoints() {
    assert_eq!(Solution::kth_smallest(vec![vec![-5]], 1), -5);
    assert_eq!(Solution::kth_smallest(vec![vec![0, 0], vec![0, 0]], 3), 0);
    assert_eq!(
        Solution::kth_smallest(vec![vec![-1000000000, 1], vec![2, 1000000000]], 1),
        -1000000000
    );
    assert_eq!(Solution::kth_smallest(vec![vec![1, 1], vec![1, 8]], 4), 8);
}
