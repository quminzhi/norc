// 292. Nim Game (Easy)
// https://leetcode.com/problems/nim-game/
//
// Two players alternate removing one, two or three stones from a pile of n positive stones.
// Taking the final stone wins. Decide whether the first player has a winning strategy under
// optimal play.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_win_nim(n: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0292.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0292")]
fn inside_one_round() {
    assert!(Solution::can_win_nim(1));
    assert!(Solution::can_win_nim(2));
    assert!(Solution::can_win_nim(3));
    assert!(!Solution::can_win_nim(4));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0292")]
fn larger_games() {
    assert!(Solution::can_win_nim(5));
    assert!(!Solution::can_win_nim(8));
    assert!(!Solution::can_win_nim(12));
    assert!(Solution::can_win_nim(2147483647));
}
