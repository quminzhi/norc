// 122. Best Time to Buy and Sell Stock II
// Idea: Sum the positive daily changes. Consecutive gains equal holding across the whole rise.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        prices.windows(2).map(|p| (p[1] - p[0]).max(0)).sum()
    }
}
