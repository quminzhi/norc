// 309. Best Time to Buy and Sell Stock with Cooldown
// Idea: Track profits for holding, selling today and resting without a share. A purchase can
// only follow the resting state.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let (mut hold, mut sold, mut rest) = (-prices[0], 0, 0);
        for &price in &prices[1..] {
            (hold, sold, rest) = (hold.max(rest - price), hold + price, rest.max(sold));
        }
        rest.max(sold)
    }
}
