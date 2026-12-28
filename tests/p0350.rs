// 350. Intersection of Two Arrays II (Easy)
// https://leetcode.com/problems/intersection-of-two-arrays-ii/
//
// Return the multiset intersection of two nonempty integer arrays. A common value must appear
// as many times as it occurs in the array with fewer copies of that value. The order of the
// output is unrestricted.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn intersect(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0350.rs");

struct Solution;

fn check(a: Vec<i32>, b: Vec<i32>, mut expected: Vec<i32>) {
    let mut actual = Solution::intersect(a, b);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0350")]
fn match_copies_once() {
    check(vec![1, 2, 2, 1], vec![2, 2], vec![2, 2]);
    check(vec![4, 9, 5], vec![9, 4, 9, 8, 4], vec![4, 9]);
    check(vec![0, 0, 0, 1], vec![1, 1, 0, 0], vec![0, 0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0350")]
fn asymmetric_lengths_or_absent() {
    check(vec![2], vec![1, 2, 2], vec![2]);
    check(vec![2, 2, 1], vec![2], vec![2]);
    check(vec![1], vec![3], vec![]);
}
