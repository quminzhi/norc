// 235. Lowest Common Ancestor of a Binary Search Tree (Medium)
// https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-search-tree/
//
// The input is a binary search tree. Two distinct nodes p and q are guaranteed to occur in
// the tree. Return the deepest original node whose subtree contains both. A node belongs to
// its own subtree. Keys are unique.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0235.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(root: Tree, p: i32, q: i32, expected: i32) {
    fn find(root: &Tree, value: i32) -> Tree {
        let node = root.as_ref()?;
        let data = node.borrow();
        if data.val == value {
            return Some(node.clone());
        }
        find(&data.left, value).or_else(|| find(&data.right, value))
    }
    let a = find(&root, p);
    let b = find(&root, q);
    assert!(a.is_some() && b.is_some());
    let target = find(&root, expected).unwrap();
    let answer = Solution::lowest_common_ancestor(root, a, b).unwrap();
    assert!(
        Rc::ptr_eq(&answer, &target),
        "expected original node with value {expected}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0235")]
fn split_or_ancestor() {
    check(tree![6, 2, 8, 0, 4, 7, 9, null, null, 3, 5], 2, 8, 6);
    check(tree![6, 2, 8, 0, 4, 7, 9, null, null, 3, 5], 4, 2, 2);
    check(tree![6, 2, 8, 0, 4, 7, 9, null, null, 3, 5], 3, 5, 4);
    check(tree![6, 2, 8, 0, 4, 7, 9, null, null, 3, 5], 9, 7, 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0235")]
fn skewed_trees() {
    check(tree![2, 1], 1, 2, 2);
    check(tree![-2, null, 0, null, 1], 1, 0, 0);
}
