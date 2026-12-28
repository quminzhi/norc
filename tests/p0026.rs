// 26. Remove Duplicates from Sorted Array (Easy)
// https://leetcode.com/problems/remove-duplicates-from-sorted-array/
//
// A nondecreasing array of 1 to 30,000 integers may contain repeated values. Compact it in
// place so its first k positions contain each distinct value once in increasing order. Return
// k. The contents after this prefix do not matter.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0026.rs");

struct Solution;

fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    let k = Solution::remove_duplicates(&mut nums);
    assert_eq!(k as usize, expected.len());
    assert_eq!(&nums[..expected.len()], expected.as_slice());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0026")]
fn runs_at_start_middle_and_end() {
    check(vec![1, 1, 2], vec![1, 2]);
    check(vec![0, 0, 1, 1, 1, 2, 2, 3, 3, 4], vec![0, 1, 2, 3, 4]);
    check(vec![-3, -1, -1, 0, 0], vec![-3, -1, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0026")]
fn all_equal_or_unique() {
    check(vec![4], vec![4]);
    check(vec![2, 2, 2], vec![2]);
    check(vec![-100, 0, 100], vec![-100, 0, 100]);
}
