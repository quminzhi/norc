// 173. Binary Search Tree Iterator
// Idea: Keep the unvisited left spine on a stack. On each pop, descend into the right subtree.
// Time: O(h) setup, O(1) amortized next, O(1) has_next. Space: O(h) for tree height h.

use std::cell::RefCell;
use std::rc::Rc;

struct BSTIterator {
    stack: Vec<Rc<RefCell<TreeNode>>>,
}
impl BSTIterator {
    fn new(root: Option<Rc<RefCell<TreeNode>>>) -> Self {
        let mut iter = Self { stack: Vec::new() };
        iter.push_left(root);
        iter
    }

    fn push_left(&mut self, mut root: Option<Rc<RefCell<TreeNode>>>) {
        while let Some(node) = root {
            root = node.borrow().left.clone();
            self.stack.push(node);
        }
    }

    fn next(&mut self) -> i32 {
        let node = self.stack.pop().unwrap();
        let node = node.borrow();
        self.push_left(node.right.clone());
        node.val
    }

    fn has_next(&self) -> bool {
        !self.stack.is_empty()
    }
}
