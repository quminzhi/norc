// 55. Jump Game (Medium)
// https://leetcode.com/problems/jump-game/
//
// Given a nonempty array of nonnegative jump limits, decide whether the last index is
// reachable from index 0. At index i, choose any forward distance up to nums[i]. A zero
// blocks further progress from that index, but it can be jumped over.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0055.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn examples() {
    assert!(Solution::can_jump(vec![2, 3, 1, 1, 4]));
    assert!(!Solution::can_jump(vec![3, 2, 1, 0, 4]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn short_and_blocked() {
    assert!(Solution::can_jump(vec![0]));
    assert!(!Solution::can_jump(vec![0, 1]));
    assert!(Solution::can_jump(vec![1, 0]));
    assert!(!Solution::can_jump(vec![1, 0, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0055")]
fn skip_zeroes() {
    assert!(Solution::can_jump(vec![2, 0, 2, 0, 0]));
    assert!(!Solution::can_jump(vec![2, 0, 0, 1]));
    assert!(Solution::can_jump(vec![5, 0, 0]));
}
