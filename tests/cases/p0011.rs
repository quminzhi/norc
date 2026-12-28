struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0011")]
fn width_and_limiting_height() {
    assert_eq!(Solution::max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
    assert_eq!(Solution::max_area(vec![1, 2, 4, 3]), 4);
    assert_eq!(Solution::max_area(vec![1, 9, 9, 1]), 9);
    assert_eq!(Solution::max_area(vec![5, 1, 1, 5]), 15);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0011")]
fn short_or_flat() {
    assert_eq!(Solution::max_area(vec![1, 1]), 1);
    assert_eq!(Solution::max_area(vec![0, 9]), 0);
    assert_eq!(Solution::max_area(vec![0, 0, 0]), 0);
    assert_eq!(Solution::max_area(vec![7, 7, 7, 7]), 21);
}
