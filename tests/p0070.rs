// 70. Climbing Stairs (Easy)
// https://leetcode.com/problems/climbing-stairs/
//
// You are standing at step 0 of a staircase with n steps, where 1 <= n <= 45. Each move
// climbs one or two steps. Count the ordered sequences of moves that finish exactly on step
// n.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn climb_stairs(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0070.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn small_stairs() {
    assert_eq!(Solution::climb_stairs(1), 1);
    assert_eq!(Solution::climb_stairs(2), 2);
    assert_eq!(Solution::climb_stairs(3), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn mixed_stride_lengths() {
    assert_eq!(Solution::climb_stairs(4), 5);
    assert_eq!(Solution::climb_stairs(5), 8);
    assert_eq!(Solution::climb_stairs(10), 89);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0070")]
fn large_counts() {
    assert_eq!(Solution::climb_stairs(30), 1346269);
    assert_eq!(Solution::climb_stairs(45), 1836311903);
}
