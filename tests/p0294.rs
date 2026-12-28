// 294. Flip Game II (Medium)
// https://leetcode.com/problems/flip-game-ii/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Two players alternate replacing an adjacent pair of plus signs with two minus signs. A
// player with no legal move loses. Return whether the first player can force a win on the
// given string of plus and minus signs.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_win(current_state: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0294.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0294")]
fn winning_and_losing_runs() {
    assert!(Solution::can_win("++".to_owned()));
    assert!(Solution::can_win("+++".to_owned()));
    assert!(Solution::can_win("++++".to_owned()));
    assert!(!Solution::can_win("+++++".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0294")]
fn separated_runs() {
    assert!(!Solution::can_win("+".to_owned()));
    assert!(!Solution::can_win("----".to_owned()));
    assert!(!Solution::can_win("++-++".to_owned()));
    assert!(Solution::can_win("++--+".to_owned()));
    assert!(Solution::can_win("++-++-++".to_owned()));
}
