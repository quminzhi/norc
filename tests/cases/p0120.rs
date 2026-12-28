struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn mixed_paths() {
    assert_eq!(
        Solution::minimum_total(vec![vec![2], vec![3, 4], vec![6, 5, 7], vec![4, 1, 8, 3]]),
        11
    );
    assert_eq!(
        Solution::minimum_total(vec![vec![1], vec![2, 3], vec![9, 9, 0]]),
        4
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn negative_entries() {
    assert_eq!(Solution::minimum_total(vec![vec![-10]]), -10);
    assert_eq!(
        Solution::minimum_total(vec![vec![-1], vec![2, 3], vec![1, -1, -3]]),
        -1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn edge_paths_and_ties() {
    assert_eq!(
        Solution::minimum_total(vec![vec![1], vec![2, 9], vec![3, 8, 9]]),
        6
    );
    assert_eq!(
        Solution::minimum_total(vec![vec![0], vec![0, 0], vec![0, 0, 0]]),
        0
    );
}
