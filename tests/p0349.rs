// 349. Intersection of Two Arrays (Easy)
// https://leetcode.com/problems/intersection-of-two-arrays/
//
// Return each integer that occurs in both arrays exactly once. Output order is arbitrary.
// Both inputs are nonempty and may contain duplicates.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn intersection(nums1: Vec<i32>, nums2: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0349.rs");

struct Solution;

fn check(a: Vec<i32>, b: Vec<i32>, mut expected: Vec<i32>) {
    let mut actual = Solution::intersection(a, b);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0349")]
fn duplicates_and_order() {
    check(vec![1, 2, 2, 1], vec![2, 2], vec![2]);
    check(vec![4, 9, 5], vec![9, 4, 9, 8, 4], vec![4, 9]);
    check(vec![0, 0, 1], vec![1, 1, 0], vec![0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0349")]
fn disjoint_and_singleton() {
    check(vec![1], vec![2], vec![]);
    check(vec![9], vec![9], vec![9]);
    check(vec![1, 4], vec![2, 3], vec![]);
}
