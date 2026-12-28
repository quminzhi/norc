// 79. Word Search
// Idea: Backtrack from each matching cell, marking a cell only during the current path.
// Time: O(m * n * 3^L) for word length L. Space: O(L) auxiliary.

impl Solution {
    pub fn exist(mut board: Vec<Vec<char>>, word: String) -> bool {
        fn search(grid: &mut [Vec<char>], row: usize, col: usize, word: &[u8]) -> bool {
            if row >= grid.len() || col >= grid[0].len() || grid[row][col] != word[0] as char {
                return false;
            }
            if word.len() == 1 {
                return true;
            }
            let saved = grid[row][col];
            grid[row][col] = '\0';
            let rest = &word[1..];
            let found = (row > 0 && search(grid, row - 1, col, rest))
                || (col > 0 && search(grid, row, col - 1, rest))
                || search(grid, row + 1, col, rest)
                || search(grid, row, col + 1, rest);
            grid[row][col] = saved;
            found
        }
        if word.len() > board.len() * board[0].len() {
            return false;
        }
        for row in 0..board.len() {
            for col in 0..board[0].len() {
                if search(&mut board, row, col, word.as_bytes()) {
                    return true;
                }
            }
        }
        false
    }
}
