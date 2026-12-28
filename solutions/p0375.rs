// 375. Guess Number Higher or Lower II
// Idea: For each interval try every first guess. Minimize its cost plus the larger cost of
// the two remaining subintervals.
// Time: O(n^3). Space: O(n^2).

impl Solution {
    pub fn get_money_amount(n: i32) -> i32 {
        let n = n as usize;
        let mut cost = vec![vec![0; n + 2]; n + 2];
        for width in 2..=n {
            for low in 1..=n - width + 1 {
                let high = low + width - 1;
                cost[low][high] = (low..=high)
                    .map(|guess| guess as i32 + cost[low][guess - 1].max(cost[guess + 1][high]))
                    .min()
                    .unwrap();
            }
        }
        cost[1][n]
    }
}
