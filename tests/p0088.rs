// 88. Merge Sorted Array (Easy)
// https://leetcode.com/problems/merge-sorted-array/
//
// The first m entries of nums1 and all n entries of nums2 are sorted in nondecreasing order.
// nums1 has length m + n and ends in n zero-filled slots reserved for the merge. Overwrite
// nums1 with all m + n input values in nondecreasing order. Treat zeros in the first m
// positions as real values. Either input count may be zero.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0088.rs");

struct Solution;

fn check(left: &[i32], right: &[i32], expected: &[i32]) {
    let mut nums1 = left.to_vec();
    nums1.resize(left.len() + right.len(), 0);
    let mut nums2 = right.to_vec();
    Solution::merge(
        &mut nums1,
        left.len() as i32,
        &mut nums2,
        right.len() as i32,
    );
    assert_eq!(nums1, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0088")]
fn interleaved_values() {
    check(&[1, 2, 3], &[2, 5, 6], &[1, 2, 2, 3, 5, 6]);
    check(&[-2, 0, 0], &[-2, -1, 0], &[-2, -2, -1, 0, 0, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0088")]
fn one_empty_range() {
    check(&[], &[1], &[1]);
    check(&[-1, 0], &[], &[-1, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0088")]
fn disjoint_ranges() {
    check(&[5, 7], &[1, 2, 3], &[1, 2, 3, 5, 7]);
    check(&[1, 2], &[3, 4], &[1, 2, 3, 4]);
}
