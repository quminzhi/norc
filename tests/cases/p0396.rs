struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0396")]
fn unrotated_or_wrapped() {
    assert_eq!(Solution::max_rotate_function(vec![4, 3, 2, 6]), 26);
    assert_eq!(Solution::max_rotate_function(vec![1, 2, 3]), 8);
    assert_eq!(Solution::max_rotate_function(vec![3, 1, 2]), 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0396")]
fn negatives_and_repetition() {
    assert_eq!(Solution::max_rotate_function(vec![100]), 0);
    assert_eq!(Solution::max_rotate_function(vec![-3, -1, -2]), -5);
    assert_eq!(Solution::max_rotate_function(vec![1, 1, 1]), 3);
    assert_eq!(Solution::max_rotate_function(vec![0, -1]), 0);
}
