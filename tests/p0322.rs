// 322. Coin Change (Medium)
// https://leetcode.com/problems/coin-change/
//
// Each positive denomination in coins can be used any number of times. Return the fewest
// coins whose values total amount, or -1 if this is impossible. Zero needs no coins. The
// target is between 0 and 10,000 and there are at most 12 denominations.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0322.rs");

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
