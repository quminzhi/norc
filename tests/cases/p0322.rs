struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0322")]
fn reuse_and_non_greedy_choices() {
    assert_eq!(Solution::coin_change(vec![1, 2, 5], 11), 3);
    assert_eq!(Solution::coin_change(vec![1, 3, 4], 6), 2);
    assert_eq!(Solution::coin_change(vec![2, 4, 8], 16), 2);
    assert_eq!(Solution::coin_change(vec![5, 2], 3), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0322")]
fn zero_unreachable_and_large_coins() {
    assert_eq!(Solution::coin_change(vec![2], 0), 0);
    assert_eq!(Solution::coin_change(vec![2], 3), -1);
    assert_eq!(Solution::coin_change(vec![i32::MAX, 3], 12), 4);
    assert_eq!(Solution::coin_change(vec![1], 10000), 10000);
}
