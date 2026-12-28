// 347. Top K Frequent Elements (Medium)
// https://leetcode.com/problems/top-k-frequent-elements/
//
// Return the k most frequent distinct integers of nums in any order. The selected set is
// unique even if frequencies within the set tie. There are at most 100,000 values and k is
// between one and the number of distinct values. Aim for better than O(n log n) time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0347.rs");

struct Solution;

fn check(a: Vec<i32>, k: i32, mut expected: Vec<i32>) {
    let mut actual = Solution::top_k_frequent(a, k);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0347")]
fn frequency_not_magnitude() {
    check(vec![1, 1, 1, 2, 2, 3], 2, vec![1, 2]);
    check(vec![-3, -3, -3, 10, 2], 1, vec![-3]);
    check(vec![0, 5, 0, 5, 1], 2, vec![0, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0347")]
fn all_or_one_key() {
    check(vec![7], 1, vec![7]);
    check(vec![2, 1, 3], 3, vec![1, 2, 3]);
    check(vec![4, 4, 4, 4], 1, vec![4]);
}
