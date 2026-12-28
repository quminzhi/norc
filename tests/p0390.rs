// 390. Elimination Game (Medium)
// https://leetcode.com/problems/elimination-game/
//
// Start with the increasing sequence from 1 to n. In each pass discard the first encountered
// value and every other value thereafter. Alternate the direction of scanning, beginning on
// the left. Return the last survivor for 1 <= n <= 10^9.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn last_remaining(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0390.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0390")]
fn small_counts() {
    assert_eq!(Solution::last_remaining(1), 1);
    assert_eq!(Solution::last_remaining(2), 2);
    assert_eq!(Solution::last_remaining(3), 2);
    assert_eq!(Solution::last_remaining(4), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0390")]
fn alternating_direction() {
    assert_eq!(Solution::last_remaining(6), 4);
    assert_eq!(Solution::last_remaining(8), 6);
    assert_eq!(Solution::last_remaining(9), 6);
    assert_eq!(Solution::last_remaining(24), 14);
}
