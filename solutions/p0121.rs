// 121. Best Time to Buy and Sell Stock
// Idea: Track the cheapest earlier price and the best profit from selling today.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut cheapest = i32::MAX;
        let mut best = 0;
        for price in prices {
            cheapest = cheapest.min(price);
            best = best.max(price - cheapest);
        }
        best
    }
}
