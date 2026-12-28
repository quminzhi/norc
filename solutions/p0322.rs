// 322. Coin Change
// Idea: Build minimum counts for increasing totals by considering every possible final coin.
// Time: O(amount * coins.len()). Space: O(amount).

impl Solution {
    pub fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
        let amount = amount as usize;
        let mut best = vec![amount + 1; amount + 1];
        best[0] = 0;
        for coin in coins {
            let c = coin as usize;
            for total in c..=amount {
                best[total] = best[total].min(best[total - c] + 1);
            }
        }
        if best[amount] > amount {
            -1
        } else {
            best[amount] as i32
        }
    }
}
