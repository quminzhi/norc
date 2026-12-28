// 200. Number of Islands
// Idea: Each new land cell starts one island. Flood-fill its four-way component before counting again.
// Time: O(m*n). Space: O(m*n) stack.

impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        let mut grid = grid;
        let (rows, cols) = (grid.len(), grid[0].len());
        let mut islands = 0;
        let mut stack = Vec::new();
        for row in 0..rows {
            for col in 0..cols {
                if grid[row][col] != '1' {
                    continue;
                }
                islands += 1;
                grid[row][col] = '0';
                stack.push((row, col));
                while let Some((i, j)) = stack.pop() {
                    let neighbors = [
                        (i.wrapping_sub(1), j),
                        (i + 1, j),
                        (i, j.wrapping_sub(1)),
                        (i, j + 1),
                    ];
                    for (r, c) in neighbors {
                        if r < rows && c < cols && grid[r][c] == '1' {
                            grid[r][c] = '0';
                            stack.push((r, c));
                        }
                    }
                }
            }
        }
        islands
    }
}
