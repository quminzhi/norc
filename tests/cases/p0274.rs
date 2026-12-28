struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0274")]
fn varied_counts() {
    assert_eq!(Solution::h_index(vec![3, 0, 6, 1, 5]), 3);
    assert_eq!(Solution::h_index(vec![1, 3, 1]), 1);
    assert_eq!(Solution::h_index(vec![8, 3, 3, 3, 2]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0274")]
fn boundaries() {
    assert_eq!(Solution::h_index(vec![0]), 0);
    assert_eq!(Solution::h_index(vec![0, 0]), 0);
    assert_eq!(Solution::h_index(vec![1000]), 1);
    assert_eq!(Solution::h_index(vec![9, 8, 7]), 3);
}
