struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn examples() {
    assert!(Solution::search_matrix(
        vec![vec![1, 3, 5, 7], vec![10, 11, 16, 20], vec![23, 30, 34, 60]],
        3
    ));
    assert!(!Solution::search_matrix(
        vec![vec![1, 3, 5, 7], vec![10, 11, 16, 20], vec![23, 30, 34, 60]],
        13
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn boundaries_and_gaps() {
    assert!(Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], -3));
    assert!(Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 4));
    assert!(!Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 0));
    assert!(!Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 5));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn thin_matrices() {
    assert!(!Solution::search_matrix(vec![vec![1]], 0));
    assert!(Solution::search_matrix(vec![vec![1]], 1));
    assert!(Solution::search_matrix(vec![vec![-1, -1, 2]], -1));
    assert!(Solution::search_matrix(vec![vec![-4], vec![2], vec![7]], 2));
}
