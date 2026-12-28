// 121. Best Time to Buy and Sell Stock (Easy)
// https://leetcode.com/problems/best-time-to-buy-and-sell-stock/
//
// A nonempty array gives one stock price per day, in chronological order. Buy one share and
// sell it on a later day, or skip trading altogether. Return the largest possible profit.
// Only one transaction is allowed. There are at most 100,000 days. Prices range from 0 to
// 10,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0121.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0121")]
fn sell_only_after_buying() {
    assert_eq!(Solution::max_profit(vec![7, 1, 5, 3, 6, 4]), 5);
    assert_eq!(Solution::max_profit(vec![8, 2, 7, 1, 4]), 5);
    assert_eq!(Solution::max_profit(vec![3, 5, 1, 9]), 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0121")]
fn no_gain() {
    assert_eq!(Solution::max_profit(vec![5]), 0);
    assert_eq!(Solution::max_profit(vec![7, 6, 4, 3, 1]), 0);
    assert_eq!(Solution::max_profit(vec![4, 4, 4]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0121")]
fn boundaries_and_ties() {
    assert_eq!(Solution::max_profit(vec![0, 10000]), 10000);
    assert_eq!(Solution::max_profit(vec![2, 2, 3, 3, 7]), 5);
    assert_eq!(Solution::max_profit(vec![1, 4, 2, 6]), 5);
}
