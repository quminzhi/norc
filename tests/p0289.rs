// 289. Game of Life (Medium)
// https://leetcode.com/problems/game-of-life/
//
// Update a nonempty binary matrix by one simultaneous generation of Life. Count live cells
// (1) in the eight neighboring positions inside the board. A dead cell becomes live with
// exactly three live neighbors. A live cell survives with two or three live neighbors. All
// other cells become or stay dead. Modify the board in place.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn game_of_life(board: &mut Vec<Vec<i32>>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0289.rs");

struct Solution;

fn check(input: &[&[i32]], want: &[&[i32]]) {
    let mut board = input.iter().map(|r| r.to_vec()).collect();
    Solution::game_of_life(&mut board);
    assert_eq!(board, want);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0289")]
fn updates_are_simultaneous() {
    check(
        &[&[0, 1, 0], &[0, 0, 1], &[1, 1, 1], &[0, 0, 0]],
        &[&[0, 0, 0], &[1, 0, 1], &[0, 1, 1], &[0, 1, 0]],
    );
    check(
        &[&[0, 0, 0], &[1, 1, 1], &[0, 0, 0]],
        &[&[0, 1, 0], &[0, 1, 0], &[0, 1, 0]],
    );
    check(&[&[1, 1], &[1, 0]], &[&[1, 1], &[1, 1]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0289")]
fn isolation_stability_and_overcrowding() {
    check(&[&[1]], &[&[0]]);
    check(&[&[0, 0]], &[&[0, 0]]);
    check(&[&[1, 1], &[1, 1]], &[&[1, 1], &[1, 1]]);
    check(
        &[&[1, 1, 1], &[1, 1, 1], &[1, 1, 1]],
        &[&[1, 0, 1], &[0, 0, 0], &[1, 0, 1]],
    );
}
