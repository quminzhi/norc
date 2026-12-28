// 27. Remove Element (Easy)
// https://leetcode.com/problems/remove-element/
//
// Remove every occurrence of val in place from an array of up to 100 integers. Return the
// number k of remaining elements. Put all surviving values, including duplicates, in the
// first k positions in any order. Positions after k are ignored.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0027.rs");

struct Solution;

fn check(mut nums: Vec<i32>, val: i32, mut expected: Vec<i32>) {
    let k = Solution::remove_element(&mut nums, val);
    assert_eq!(k as usize, expected.len());
    let actual = &mut nums[..expected.len()];
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected.as_slice());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0027")]
fn mixed_runs_preserve_multiplicities() {
    check(vec![3, 2, 2, 3], 3, vec![2, 2]);
    check(vec![0, 1, 2, 2, 3, 0, 4, 2], 2, vec![0, 0, 1, 3, 4]);
    check(vec![5, 4, 3], 4, vec![3, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0027")]
fn empty_all_or_no_removals() {
    check(vec![], 1, vec![]);
    check(vec![4], 4, vec![]);
    check(vec![0, 0, 0], 0, vec![]);
    check(vec![7, 6, 6], 9, vec![6, 6, 7]);
}
