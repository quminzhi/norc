// 289. Game of Life
// Idea: Read the old state from bit zero and store the next state in bit one. Shift after
// every cell has been evaluated.
// Time: O(rows * cols). Space: O(1).

#[allow(clippy::ptr_arg)]
impl Solution {
    pub fn game_of_life(board: &mut Vec<Vec<i32>>) {
        let (m, n) = (board.len(), board[0].len());
        for i in 0..m {
            for j in 0..n {
                let mut live = 0;
                for row in &board[i.saturating_sub(1)..(i + 2).min(m)] {
                    for cell in &row[j.saturating_sub(1)..(j + 2).min(n)] {
                        live += cell & 1;
                    }
                }
                live -= board[i][j];
                if live == 3 || (live == 2 && board[i][j] == 1) {
                    board[i][j] |= 2;
                }
            }
        }
        for row in board {
            for cell in row {
                *cell >>= 1;
            }
        }
    }
}
