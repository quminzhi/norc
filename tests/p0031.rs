// 31. Next Permutation (Medium)
// https://leetcode.com/problems/next-permutation/
//
// Rearrange nums in place to the lexicographically next greater permutation of its values. If
// the current arrangement is already the greatest, wrap around to the smallest. Equal values
// are allowed. Use constant extra storage. The length is between 1 and 100. Values range from
// 0 to 100.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn next_permutation(nums: &mut Vec<i32>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0031.rs");

struct Solution;

fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    Solution::next_permutation(&mut nums);
    assert_eq!(nums, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0031")]
fn successor_and_carry() {
    check(vec![1, 2, 3], vec![1, 3, 2]);
    check(vec![1, 3, 2], vec![2, 1, 3]);
    check(vec![1, 5, 4, 3, 2], vec![2, 1, 3, 4, 5]);
    check(vec![2, 3, 1, 3, 3], vec![2, 3, 3, 1, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0031")]
fn wrap_and_duplicates() {
    check(vec![3, 2, 1], vec![1, 2, 3]);
    check(vec![1, 1, 5], vec![1, 5, 1]);
    check(vec![2, 2, 1], vec![1, 2, 2]);
    check(vec![4, 4], vec![4, 4]);
    check(vec![7], vec![7]);
}
