// 63. Unique Paths II
// Idea: Roll path counts across each row. Clear blocked cells and cap counts on paths that cannot reach the goal.
// Time: O(m * n). Space: O(n).

impl Solution {
    pub fn unique_paths_with_obstacles(obstacle_grid: Vec<Vec<i32>>) -> i32 {
        let n = obstacle_grid[0].len();
        let mut ways = vec![0_i32; n];
        ways[0] = 1;
        for row in obstacle_grid {
            for (j, cell) in row.into_iter().enumerate() {
                if cell == 1 {
                    ways[j] = 0;
                } else if j > 0 {
                    // Unreachable regions can have more paths than the final answer.
                    ways[j] = ways[j].saturating_add(ways[j - 1]);
                }
            }
        }
        ways[n - 1]
    }
}
