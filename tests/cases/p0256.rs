struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0256")]
fn choose_across_rows() {
    assert_eq!(
        Solution::min_cost(vec![vec![17, 2, 17], vec![16, 16, 5], vec![14, 3, 19]]),
        10
    );
    assert_eq!(Solution::min_cost(vec![vec![7, 6, 2]]), 2);
    assert_eq!(
        Solution::min_cost(vec![vec![1, 10, 10], vec![1, 20, 20]]),
        11
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0256")]
fn ties_and_alternation() {
    assert_eq!(
        Solution::min_cost(vec![vec![2, 2, 2], vec![2, 2, 2], vec![2, 2, 2]]),
        6
    );
    assert_eq!(
        Solution::min_cost(vec![vec![3, 2, 4], vec![4, 2, 1], vec![9, 9, 1]]),
        6
    );
    assert_eq!(
        Solution::min_cost(vec![vec![1, 2, 3], vec![2, 1, 3], vec![1, 2, 3]]),
        3
    );
}
