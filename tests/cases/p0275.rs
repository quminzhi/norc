struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0275")]
fn crossing_point() {
    assert_eq!(Solution::h_index(vec![0, 1, 3, 5, 6]), 3);
    assert_eq!(Solution::h_index(vec![1, 2, 100]), 2);
    assert_eq!(Solution::h_index(vec![2, 2, 2, 2]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0275")]
fn boundaries() {
    assert_eq!(Solution::h_index(vec![0]), 0);
    assert_eq!(Solution::h_index(vec![0, 0]), 0);
    assert_eq!(Solution::h_index(vec![7]), 1);
    assert_eq!(Solution::h_index(vec![3, 8, 9]), 3);
}
