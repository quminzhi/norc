struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn square_and_wide() {
    assert_eq!(
        Solution::spiral_order(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]),
        vec![1, 2, 3, 6, 9, 8, 7, 4, 5]
    );
    assert_eq!(
        Solution::spiral_order(vec![
            vec![1, 2, 3, 4],
            vec![5, 6, 7, 8],
            vec![9, 10, 11, 12]
        ]),
        vec![1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn single_row_or_column() {
    assert_eq!(Solution::spiral_order(vec![vec![-3]]), vec![-3]);
    assert_eq!(Solution::spiral_order(vec![vec![2, 1, 0]]), vec![2, 1, 0]);
    assert_eq!(
        Solution::spiral_order(vec![vec![2], vec![1], vec![0]]),
        vec![2, 1, 0]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn narrow_or_tall() {
    assert_eq!(
        Solution::spiral_order(vec![vec![1, 2], vec![3, 4], vec![5, 6]]),
        vec![1, 2, 4, 6, 5, 3]
    );
    assert_eq!(
        Solution::spiral_order(vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
            vec![7, 8, 9],
            vec![10, 11, 12]
        ]),
        vec![1, 2, 3, 6, 9, 12, 11, 10, 7, 4, 5, 8]
    );
}
