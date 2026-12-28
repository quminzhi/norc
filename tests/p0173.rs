// 173. Binary Search Tree Iterator (Medium)
// https://leetcode.com/problems/binary-search-tree-iterator/
//
// Implement an iterator over a nonempty binary search tree. Initially no value has been
// consumed. Each next call returns the smallest remaining value and advances the iterator.
// has_next reports whether a value remains without advancing. Calls to next are always valid.
// Aim for O(1) amortized time per operation and O(h) extra space for height h.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;
#[cfg(not(feature = "reference"))]
struct BSTIterator {}

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl BSTIterator {
    fn new(root: Option<Rc<RefCell<TreeNode>>>) -> Self {
        todo!()
    }
    fn next(&mut self) -> i32 {
        todo!()
    }
    fn has_next(&self) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0173.rs");

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(root: Tree, expected: &[i32]) {
    let mut iterator = BSTIterator::new(root);
    for &value in expected {
        assert!(iterator.has_next());
        assert!(iterator.has_next());
        assert_eq!(iterator.next(), value);
    }
    assert!(!iterator.has_next());
    assert!(!iterator.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn repeated_queries_do_not_consume_keys() {
    check(tree![7, 3, 15, null, null, 9, 20], &[3, 7, 9, 15, 20]);
    check(tree![1], &[1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn skewed_and_balanced_trees() {
    check(tree![3, 2, null, 1], &[1, 2, 3]);
    check(tree![1, null, 2, null, 3], &[1, 2, 3]);
    check(tree![4, 2, 6, 1, 3, 5, 7], &[1, 2, 3, 4, 5, 6, 7]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn next_without_prior_query() {
    let mut iter = BSTIterator::new(tree![3, 1, 5]);
    assert_eq!(iter.next(), 1);
    assert_eq!(iter.next(), 3);
    assert!(iter.has_next());
    assert_eq!(iter.next(), 5);
    assert!(!iter.has_next());
}
