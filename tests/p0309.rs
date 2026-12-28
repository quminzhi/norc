// 309. Best Time to Buy and Sell Stock with Cooldown (Medium)
// https://leetcode.com/problems/best-time-to-buy-and-sell-stock-with-cooldown/
//
// For a nonempty list of daily stock prices, maximize profit with at most one share held at
// once. Buy before selling, and wait through the day immediately after a sale before buying
// again. Begin without shares and allow zero transactions.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0309.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0309")]
fn cooldown_matters() {
    assert_eq!(Solution::max_profit(vec![1, 2, 3, 0, 2]), 3);
    assert_eq!(Solution::max_profit(vec![1, 2, 1, 2]), 1);
    assert_eq!(Solution::max_profit(vec![1, 4, 0, 1, 5]), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0309")]
fn flat_and_short_series() {
    assert_eq!(Solution::max_profit(vec![1]), 0);
    assert_eq!(Solution::max_profit(vec![2, 1]), 0);
    assert_eq!(Solution::max_profit(vec![1, 2]), 1);
    assert_eq!(Solution::max_profit(vec![3, 3, 3]), 0);
    assert_eq!(Solution::max_profit(vec![9, 7, 4, 1]), 0);
}
