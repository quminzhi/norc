// 348. Design Tic-Tac-Toe
// Idea: Add opposite signs for the players to row, column and diagonal totals. Absolute value
// n signals a win.
// Time: O(n) initialization and O(1) per move. Space: O(n).

struct TicTacToe {
    rows: Vec<i32>,
    cols: Vec<i32>,
    diagonals: [i32; 2],
}
impl TicTacToe {
    fn new(n: i32) -> Self {
        Self {
            rows: vec![0; n as usize],
            cols: vec![0; n as usize],
            diagonals: [0; 2],
        }
    }
    fn play(&mut self, row: i32, col: i32, player: i32) -> i32 {
        let score = if player == 1 { 1 } else { -1 };
        let n = self.rows.len() as i32;
        let r = &mut self.rows[row as usize];
        let c = &mut self.cols[col as usize];
        *r += score;
        *c += score;
        if row == col {
            self.diagonals[0] += score;
        }
        if row + col == n - 1 {
            self.diagonals[1] += score;
        }
        if [*r, *c, self.diagonals[0], self.diagonals[1]]
            .iter()
            .any(|v| v.abs() == n)
        {
            player
        } else {
            0
        }
    }
}
