// 348. Design Tic-Tac-Toe (Medium)
// https://leetcode.com/problems/design-tic-tac-toe/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Two players place marks on empty cells of an n by n board. Each valid move supplies
// zero-based row and column coordinates and a player (1 or 2). Return the winner's number if
// the player now owns a complete row, column or diagonal. Otherwise return zero. No moves
// follow a win. The Rust method is named play.

struct TicTacToe {}
#[allow(unused_variables)]
impl TicTacToe {
    fn new(n: i32) -> Self {
        todo!()
    }
    fn play(&mut self, row: i32, col: i32, player: i32) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0348.rs");
