// 173. Binary Search Tree Iterator (Medium)
// https://leetcode.com/problems/binary-search-tree-iterator/
//
// Implement an iterator over a nonempty binary search tree. Initially no value has been
// consumed. Each next call returns the smallest remaining value and advances the iterator.
// has_next reports whether a value remains without advancing. Calls to next are always valid.
// Aim for O(1) amortized time per operation and O(h) extra space for height h.

use std::cell::RefCell;
use std::rc::Rc;
struct BSTIterator {}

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
include!("cases/p0173.rs");
