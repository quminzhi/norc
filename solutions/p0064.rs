// 64. Minimum Path Sum
// Idea: Update a rolling row with each cell's cost plus the cheaper path from above or the left.
// Time: O(m * n). Space: O(n).

impl Solution {
    pub fn min_path_sum(grid: Vec<Vec<i32>>) -> i32 {
        let width = grid[0].len();
        let mut costs = vec![i32::MAX; width + 1];
        costs[1] = 0;
        for row in grid {
            for (i, cost) in row.into_iter().enumerate() {
                costs[i + 1] = cost + costs[i].min(costs[i + 1]);
            }
        }
        costs[width]
    }
}
