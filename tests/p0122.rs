// 122. Best Time to Buy and Sell Stock II (Medium)
// https://leetcode.com/problems/best-time-to-buy-and-sell-stock-ii/
//
// Given a nonempty sequence of daily stock prices, maximize profit over any number of trades.
// You may hold at most one share. A purchase must precede its sale, and you may sell and buy
// again on the same day. You may skip every trade. There are at most 30,000 days and prices
// are between 0 and 10,000. Return the total profit.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0122.rs");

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
