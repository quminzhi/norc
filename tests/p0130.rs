// 130. Surrounded Regions (Medium)
// https://leetcode.com/problems/surrounded-regions/
//
// A rectangular board contains only 'X' and 'O'. An 'O' is safe if a path of horizontally or
// vertically adjacent 'O' cells connects it to any border, including itself. Change every
// other 'O' to 'X' in place. Keep all safe cells and all original 'X' cells unchanged. Both
// dimensions are between 1 and 200.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn solve(board: &mut Vec<Vec<char>>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0130.rs");

struct Solution;

fn check(input: &[&str], expected: &[&str]) {
    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|s| s.chars().collect()).collect()
    }
    let mut board = grid(input);
    Solution::solve(&mut board);
    assert_eq!(board, grid(expected), "initial board: {input:?}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0130")]
fn surrounded_and_border_regions() {
    check(
        &["XXXX", "XOOX", "XXOX", "XOXX"],
        &["XXXX", "XXXX", "XXXX", "XOXX"],
    );
    check(
        &["OOOOO", "OXXXO", "OXOXO", "OXXXO", "OOOOO"],
        &["OOOOO", "OXXXO", "OXXXO", "OXXXO", "OOOOO"],
    );
    check(&["XXX", "XXX", "XXX"], &["XXX", "XXX", "XXX"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0130")]
fn paths_can_turn_but_not_cross_diagonals() {
    check(&["OXX", "XOX", "XXO"], &["OXX", "XXX", "XXO"]);
    let winding = ["XXOXX", "XXOOX", "XOOOX", "XOXXX", "XXXXX"];
    check(&winding, &winding);
    let all_open = ["OOOO", "OOOO", "OOOO"];
    check(&all_open, &all_open);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0130")]
fn narrow_boards_are_all_border() {
    check(&["O"], &["O"]);
    check(&["XOOOX"], &["XOOOX"]);
    check(&["X", "O", "X"], &["X", "O", "X"]);
}
