struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0033")]
fn both_sides_of_rotation() {
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 7), 3);
    assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 3), -1);
    assert_eq!(Solution::search(vec![3, 1], 1), 1);
    assert_eq!(Solution::search(vec![2, 3, 4, 5, 1], 2), 0);
    assert_eq!(Solution::search(vec![5, -2, 0, 3], 0), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0033")]
fn unrotated_or_single() {
    assert_eq!(Solution::search(vec![1], 0), -1);
    assert_eq!(Solution::search(vec![1], 1), 0);
    assert_eq!(Solution::search(vec![-8, -1, 0, 5], 5), 3);
    assert_eq!(Solution::search(vec![1, 3, 5], 2), -1);
}
