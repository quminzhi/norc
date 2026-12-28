struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0287")]
fn duplicated_twice() {
    assert_eq!(Solution::find_duplicate(vec![1, 3, 4, 2, 2]), 2);
    assert_eq!(Solution::find_duplicate(vec![3, 1, 3, 4, 2]), 3);
    assert_eq!(Solution::find_duplicate(vec![1, 1]), 1);
    assert_eq!(Solution::find_duplicate(vec![4, 3, 2, 1, 4]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0287")]
fn repeated_more_than_twice() {
    assert_eq!(Solution::find_duplicate(vec![3, 3, 3, 3, 3]), 3);
    assert_eq!(Solution::find_duplicate(vec![2, 4, 2, 2, 1]), 2);
    assert_eq!(Solution::find_duplicate(vec![1, 1, 2, 1, 4]), 1);
}
