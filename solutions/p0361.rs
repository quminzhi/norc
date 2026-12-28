// 361. Bomb Enemy
// Idea: Recount enemies only at the start of each horizontal or vertical segment between
// walls, then reuse the totals.
// Time: O(rows * columns). Space: O(columns).

impl Solution {
    pub fn max_killed_enemies(grid: Vec<Vec<char>>) -> i32 {
        let mut vertical = vec![0; grid[0].len()];
        let mut best = 0;
        for (r, row) in grid.iter().enumerate() {
            let mut horizontal = 0;
            for (c, &cell) in row.iter().enumerate() {
                if c == 0 || row[c - 1] == 'W' {
                    horizontal = row[c..]
                        .iter()
                        .take_while(|&&x| x != 'W')
                        .filter(|&&x| x == 'E')
                        .count();
                }
                if r == 0 || grid[r - 1][c] == 'W' {
                    vertical[c] = grid[r..]
                        .iter()
                        .take_while(|line| line[c] != 'W')
                        .filter(|line| line[c] == 'E')
                        .count();
                }
                if cell == '0' {
                    best = best.max(horizontal + vertical[c]);
                }
            }
        }
        best as i32
    }
}
