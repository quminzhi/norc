struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0255")]
fn valid_preorders() {
    assert!(Solution::verify_preorder(vec![5, 2, 1, 3, 6]));
    assert!(Solution::verify_preorder(vec![1, 2, 3, 4]));
    assert!(Solution::verify_preorder(vec![4, 3, 2, 1]));
    assert!(Solution::verify_preorder(vec![7]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0255")]
fn violated_ancestor_bounds() {
    assert!(!Solution::verify_preorder(vec![5, 2, 6, 1, 3]));
    assert!(!Solution::verify_preorder(vec![8, 5, 1, 7, 10, 6]));
    assert!(!Solution::verify_preorder(vec![3, 5, 2]));
}
