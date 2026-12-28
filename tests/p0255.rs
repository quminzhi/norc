// 255. Verify Preorder Sequence in Binary Search Tree (Medium)
// https://leetcode.com/problems/verify-preorder-sequence-in-binary-search-tree/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Given a nonempty array of distinct integers, decide whether it can be the preorder
// traversal of a binary search tree with strict key ordering. Preorder visits a node before
// its left and right subtrees. Aim for linear time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn verify_preorder(preorder: Vec<i32>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0255.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0255")]
fn valid_preorders() {
    assert!(Solution::verify_preorder(vec![5, 2, 1, 3, 6]));
    assert!(Solution::verify_preorder(vec![1, 2, 3, 4]));
    assert!(Solution::verify_preorder(vec![4, 3, 2, 1]));
    assert!(Solution::verify_preorder(vec![7]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0255")]
fn violated_ancestor_bounds() {
    assert!(!Solution::verify_preorder(vec![5, 2, 6, 1, 3]));
    assert!(!Solution::verify_preorder(vec![8, 5, 1, 7, 10, 6]));
    assert!(!Solution::verify_preorder(vec![3, 5, 2]));
}
