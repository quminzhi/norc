struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0240")]
fn overlapping_rows() {
    assert!(Solution::search_matrix(
        vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30]
        ],
        5
    ));
    assert!(!Solution::search_matrix(
        vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30]
        ],
        20
    ));
    assert!(Solution::search_matrix(
        vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30]
        ],
        18
    ));
    assert!(Solution::search_matrix(
        vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30]
        ],
        15
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0240")]
fn degenerate_shapes() {
    assert!(Solution::search_matrix(vec![vec![-1]], -1));
    assert!(!Solution::search_matrix(vec![vec![1, 2, 3]], 4));
    assert!(Solution::search_matrix(vec![vec![-3], vec![0], vec![8]], 0));
    assert!(!Solution::search_matrix(vec![vec![1]], 0));
}
