// 75. Sort Colors (Medium)
// https://leetcode.com/problems/sort-colors/
//
// The numbers 0, 1, and 2 label three colors. Rearrange the nonempty array in place in
// nondecreasing order. Keep the count of each color unchanged.
// Do not call a sorting routine. As a follow-up, try one pass and constant extra space.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn sort_colors(nums: &mut Vec<i32>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0075.rs");

struct Solution;

fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    Solution::sort_colors(&mut nums);
    assert_eq!(nums, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn examples() {
    check(vec![2, 0, 2, 1, 1, 0], vec![0, 0, 1, 1, 2, 2]);
    check(vec![2, 0, 1], vec![0, 1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn missing_colors() {
    check(vec![0], vec![0]);
    check(vec![1, 1, 1], vec![1, 1, 1]);
    check(vec![2, 2, 0, 2], vec![0, 2, 2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn already_sorted_and_reversed() {
    check(vec![0, 1, 1, 2], vec![0, 1, 1, 2]);
    check(vec![2, 2, 1, 0, 0], vec![0, 0, 1, 2, 2]);
    check(vec![2, 1, 2, 0, 1, 0, 0], vec![0, 0, 0, 1, 1, 2, 2]);
}
