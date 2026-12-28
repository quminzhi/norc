// 348. Design Tic-Tac-Toe (Medium)
// https://leetcode.com/problems/design-tic-tac-toe/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Two players place marks on empty cells of an n by n board. Each valid move supplies
// zero-based row and column coordinates and a player (1 or 2). Return the winner's number if
// the player now owns a complete row, column or diagonal. Otherwise return zero. No moves
// follow a win. The Rust method is named play.

#[cfg(not(feature = "reference"))]
struct TicTacToe {}
#[cfg(not(feature = "reference"))]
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
#[cfg(feature = "reference")]
include!("../solutions/p0348.rs");

fn game(n: i32, moves: &[(i32, i32)], winner: i32) {
    let mut board = TicTacToe::new(n);
    for (i, &(r, c)) in moves.iter().enumerate() {
        let player = 1 + (i % 2) as i32;
        assert_eq!(
            board.play(r, c, player),
            if i + 1 == moves.len() { winner } else { 0 }
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0348")]
fn rows_and_columns() {
    game(
        3,
        &[(0, 0), (0, 2), (2, 2), (1, 1), (2, 0), (1, 0), (2, 1)],
        1,
    );
    game(2, &[(1, 1), (0, 0), (1, 0)], 1);
    game(3, &[(1, 1), (0, 1), (2, 1), (0, 0), (1, 0), (0, 2)], 2);
    game(3, &[(1, 2), (0, 0), (0, 1), (1, 0), (1, 1), (2, 0)], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0348")]
fn diagonal_wins_and_draw() {
    game(3, &[(0, 0), (1, 0), (1, 1), (2, 0), (2, 2)], 1);
    game(3, &[(0, 0), (2, 0), (1, 2), (1, 1), (1, 0), (0, 2)], 2);
    game(
        3,
        &[
            (0, 0),
            (0, 1),
            (0, 2),
            (1, 1),
            (1, 0),
            (1, 2),
            (2, 1),
            (2, 0),
            (2, 2),
        ],
        0,
    );
}
