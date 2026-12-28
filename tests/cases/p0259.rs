struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0259")]
fn strict_inequality() {
    assert_eq!(Solution::three_sum_smaller(vec![-2, 0, 1, 3], 2), 2);
    assert_eq!(Solution::three_sum_smaller(vec![1, 2, 3], 6), 0);
    assert_eq!(Solution::three_sum_smaller(vec![1, 2, 3], 7), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0259")]
fn duplicates_and_short_arrays() {
    assert_eq!(Solution::three_sum_smaller(vec![0, 0, 0, 0], 1), 4);
    assert_eq!(Solution::three_sum_smaller(vec![0, 0, 0, 0], 0), 0);
    assert_eq!(Solution::three_sum_smaller(vec![], 0), 0);
    assert_eq!(Solution::three_sum_smaller(vec![2, 4], 9), 0);
    assert_eq!(Solution::three_sum_smaller(vec![-3, -3, -1, 2], -3), 2);
    assert_eq!(Solution::three_sum_smaller(vec![0; 3500], 1), 7_139_709_500);
}
