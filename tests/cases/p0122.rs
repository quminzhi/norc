struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0122")]
fn separate_trades() {
    assert_eq!(Solution::max_profit(vec![7, 1, 5, 3, 6, 4]), 7);
    assert_eq!(Solution::max_profit(vec![1, 4, 2, 6]), 7);
    assert_eq!(Solution::max_profit(vec![0, 10000, 0, 10000]), 20000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0122")]
fn no_trade_needed() {
    assert_eq!(Solution::max_profit(vec![9]), 0);
    assert_eq!(Solution::max_profit(vec![7, 6, 4, 3, 1]), 0);
    assert_eq!(Solution::max_profit(vec![2, 2, 2]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0122")]
fn hold_through_a_rise() {
    assert_eq!(Solution::max_profit(vec![1, 2, 3, 4, 5]), 4);
    assert_eq!(Solution::max_profit(vec![1, 1, 2, 2, 3, 3]), 2);
    assert_eq!(Solution::max_profit(vec![5, 1, 5, 5, 1]), 4);
}
