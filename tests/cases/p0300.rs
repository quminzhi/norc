struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0300")]
fn noncontiguous() {
    assert_eq!(Solution::length_of_lis(vec![10, 9, 2, 5, 3, 7, 101, 18]), 4);
    assert_eq!(Solution::length_of_lis(vec![0, 1, 0, 3, 2, 3]), 4);
    assert_eq!(Solution::length_of_lis(vec![-3, 4, -2, 2, 1, 9]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0300")]
fn ties_and_monotonicity() {
    assert_eq!(Solution::length_of_lis(vec![1]), 1);
    assert_eq!(Solution::length_of_lis(vec![7, 7, 7]), 1);
    assert_eq!(Solution::length_of_lis(vec![4, 3, 2, 1]), 1);
    assert_eq!(Solution::length_of_lis(vec![-1, 0, 1, 2]), 4);
    assert_eq!(Solution::length_of_lis(vec![1, 1, 2, 2, 3, 3]), 3);
}
