// 236. Lowest Common Ancestor of a Binary Tree (Medium)
// https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/
//
// The input is an arbitrary binary tree of up to 100,000 nodes. Two distinct nodes p and q
// are guaranteed to occur in the tree. Return the deepest original node whose subtree
// contains both. A node belongs to its own subtree. Keys are unique.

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
include!("../solutions/p0236.rs");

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
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0236")]
fn not_a_search_tree() {
    check(tree![3, 5, 1, 6, 2, 0, 8, null, null, 7, 4], 5, 1, 3);
    check(tree![3, 5, 1, 6, 2, 0, 8, null, null, 7, 4], 5, 4, 5);
    check(tree![3, 5, 1, 6, 2, 0, 8, null, null, 7, 4], 7, 4, 2);
    check(tree![3, 5, 1, 6, 2, 0, 8, null, null, 7, 4], 6, 4, 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0236")]
fn ancestor_paths() {
    check(tree![1, 2], 1, 2, 1);
    check(tree![-1, null, 4, 0], 0, 4, 4);
}
