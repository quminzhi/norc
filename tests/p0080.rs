// 80. Remove Duplicates from Sorted Array II (Medium)
// https://leetcode.com/problems/remove-duplicates-from-sorted-array-ii/
//
// The nonempty array is sorted in nondecreasing order. Modify it in place using constant
// extra space. Keep the first two copies of each value, or its only copy if it occurs once.
// Preserve order and return the new length k. Only the first k entries are checked.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0080.rs");

struct Solution;

fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    let k = Solution::remove_duplicates(&mut nums);
    assert_eq!(k, expected.len() as i32);
    assert_eq!(&nums[..k as usize], expected.as_slice());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0080")]
fn examples() {
    check(vec![1, 1, 1, 2, 2, 3], vec![1, 1, 2, 2, 3]);
    check(vec![0, 0, 1, 1, 1, 1, 2, 3, 3], vec![0, 0, 1, 1, 2, 3, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0080")]
fn already_valid() {
    check(vec![1], vec![1]);
    check(vec![2, 2], vec![2, 2]);
    check(vec![-3, -1, 0, 2], vec![-3, -1, 0, 2]);
    check(vec![1, 1, 2, 2], vec![1, 1, 2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0080")]
fn long_runs_at_the_edges() {
    check(vec![-1, -1, -1, -1], vec![-1, -1]);
    check(vec![-3, -3, -3, -2, 0, 0, 0, 0], vec![-3, -3, -2, 0, 0]);
    check(vec![5, 6, 6, 6], vec![5, 6, 6]);
}
