struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0217")]
fn duplicates() {
    assert!(Solution::contains_duplicate(vec![1, 2, 3, 1]));
    assert!(Solution::contains_duplicate(vec![3, 3]));
    assert!(Solution::contains_duplicate(vec![-1, 0, 1, -1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0217")]
fn distinct() {
    assert!(!Solution::contains_duplicate(vec![1, 2, 3, 4]));
    assert!(!Solution::contains_duplicate(vec![0]));
    assert!(!Solution::contains_duplicate(vec![-1000000000, 1000000000]));
}
