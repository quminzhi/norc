// 256. Paint House
// Idea: Track the best cost ending in each color. Each new total uses the cheaper of the two
// allowed previous colors.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn min_cost(costs: Vec<Vec<i32>>) -> i32 {
        let mut best = [0; 3];
        for row in costs {
            let [a, b, c] = best;
            best = [row[0] + b.min(c), row[1] + a.min(c), row[2] + a.min(b)];
        }
        *best.iter().min().unwrap()
    }
}
