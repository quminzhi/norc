struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn rotated_with_repetitions() {
    assert!(Solution::search(vec![2, 5, 6, 0, 0, 1, 2], 0));
    assert!(!Solution::search(vec![2, 5, 6, 0, 0, 1, 2], 3));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn equal_endpoints_hide_the_pivot() {
    assert!(Solution::search(vec![1, 0, 1, 1, 1], 0));
    assert!(Solution::search(vec![1, 1, 1, 0, 1], 0));
    assert!(Solution::search(vec![4; 9], 4));
    assert!(!Solution::search(vec![4; 9], 3));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0081")]
fn single_and_unrotated() {
    assert!(Solution::search(vec![-3], -3));
    assert!(!Solution::search(vec![-3], 0));
    assert!(Solution::search(vec![-4, -4, -1, 2], 2));
}
