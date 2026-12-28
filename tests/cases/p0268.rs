struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0268")]
fn missing_inside() {
    assert_eq!(Solution::missing_number(vec![3, 0, 1]), 2);
    assert_eq!(Solution::missing_number(vec![9, 6, 4, 2, 3, 5, 7, 0, 1]), 8);
    assert_eq!(Solution::missing_number(vec![2, 0]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0268")]
fn endpoints() {
    assert_eq!(Solution::missing_number(vec![0]), 1);
    assert_eq!(Solution::missing_number(vec![1]), 0);
    assert_eq!(Solution::missing_number(vec![0, 1]), 2);
    assert_eq!(Solution::missing_number(vec![2, 1, 3]), 0);
}
