// 36. Valid Sudoku (Medium)
// https://leetcode.com/problems/valid-sudoku/
//
// Decide whether the filled cells of a 9 by 9 Sudoku board respect the rules. Each digit from
// '1' through '9' may occur at most once in any row, column or aligned 3 by 3 box. A period
// denotes an empty cell. Do not require the board to be complete or solvable.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0036.rs");

struct Solution;

fn valid(rows: [&str; 9]) -> bool {
    Solution::is_valid_sudoku(rows.into_iter().map(|s| s.chars().collect()).collect())
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0036")]
fn empty_partial_and_complete_boards() {
    assert!(valid(["........."; 9]));
    assert!(valid([
        "53..7....",
        "6..195...",
        ".98....6.",
        "8...6...3",
        "4..8.3..1",
        "7...2...6",
        ".6....28.",
        "...419..5",
        "....8..79",
    ]));
    assert!(valid([
        "534678912",
        "672195348",
        "198342567",
        "859761423",
        "426853791",
        "713924856",
        "961537284",
        "287419635",
        "345286179",
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0036")]
fn separate_row_column_and_box_violations() {
    for ((r, c), (other_r, other_c)) in [
        ((8, 0), (8, 8)),
        ((0, 8), (8, 8)),
        ((3, 3), (5, 5)),
        ((6, 6), (8, 8)),
    ] {
        let mut board = vec![vec!['.'; 9]; 9];
        board[r][c] = '9';
        board[other_r][other_c] = '9';
        assert!(
            !Solution::is_valid_sudoku(board),
            "conflict at ({r},{c}) and ({other_r},{other_c})"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0036")]
fn diagonal_repetition_across_boxes_is_allowed() {
    let mut board = vec![vec!['.'; 9]; 9];
    board[2][2] = '1';
    board[3][3] = '1';
    assert!(Solution::is_valid_sudoku(board));
}
