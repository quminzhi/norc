// 285. Inorder Successor in BST (Medium)
// https://leetcode.com/problems/inorder-successor-in-bst/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Given a binary search tree with distinct keys and a node p belonging to it, return the
// original node with the smallest key strictly larger than p.val. Return None if p is the
// maximum. Do not modify the tree.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn inorder_successor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0285.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(root: Tree, key: i32, expected: Option<i32>) {
    let mut nodes = Vec::new();
    let mut pending: Vec<_> = root.iter().cloned().collect();
    while let Some(node) = pending.pop() {
        pending.extend(node.borrow().left.clone());
        pending.extend(node.borrow().right.clone());
        nodes.push(node);
    }
    let get = |v: i32| nodes.iter().find(|x| x.borrow().val == v).unwrap().clone();
    let before = levels(&root);
    let result = Solution::inorder_successor(root.clone(), Some(get(key)));
    assert_eq!(levels(&root), before);
    assert_eq!(
        result.as_ref().map(Rc::as_ptr),
        expected.map(|v| Rc::as_ptr(&get(v)))
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0285")]
fn ancestor_and_right_subtree() {
    check(tree![5, 3, 7, 2, 4, 6, 9], 4, Some(5));
    check(tree![5, 3, 7, 2, 4, 6, 9], 5, Some(6));
    check(tree![2, 1, 3], 1, Some(2));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0285")]
fn maximum_and_skewed() {
    check(tree![1], 1, None);
    check(tree![3, 2, 4], 4, None);
    check(tree![3, 2, null, 1], 1, Some(2));
    check(tree![1, null, 7, 2], 1, Some(2));
}
