// 130. Surrounded Regions
// Idea: Flood-fill from the boundary. Restore the marked cells and capture all other open cells.
// Time: O(m*n). Space: O(m*n) stack.

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn solve(board: &mut Vec<Vec<char>>) {
        let (m, n) = (board.len(), board[0].len());
        let mut stack = Vec::new();
        for i in 0..m {
            stack.push((i, 0));
            stack.push((i, n - 1));
        }
        for j in 0..n {
            stack.push((0, j));
            stack.push((m - 1, j));
        }
        while let Some((i, j)) = stack.pop() {
            if board[i][j] != 'O' {
                continue;
            }
            board[i][j] = '#';
            if i > 0 {
                stack.push((i - 1, j));
            }
            if j > 0 {
                stack.push((i, j - 1));
            }
            if i + 1 < m {
                stack.push((i + 1, j));
            }
            if j + 1 < n {
                stack.push((i, j + 1));
            }
        }
        for cell in board.iter_mut().flatten() {
            *cell = if *cell == '#' { 'O' } else { 'X' };
        }
    }
}
