// 96. Unique Binary Search Trees (Medium)
// https://leetcode.com/problems/unique-binary-search-trees/
//
// Count how many binary search tree structures can be made from the distinct keys 1 through
// n, using each key exactly once. Left and right children are distinct positions. Return the
// count for 1 <= n <= 19.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn num_trees(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0096.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn small_trees() {
    assert_eq!(Solution::num_trees(1), 1);
    assert_eq!(Solution::num_trees(2), 2);
    assert_eq!(Solution::num_trees(3), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn larger_trees() {
    assert_eq!(Solution::num_trees(4), 14);
    assert_eq!(Solution::num_trees(5), 42);
    assert_eq!(Solution::num_trees(10), 16796);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn largest_supported_input() {
    assert_eq!(Solution::num_trees(19), 1_767_263_190);
}
