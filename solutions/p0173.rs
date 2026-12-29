// 173. Binary Search Tree Iterator
// Idea: Save the key and pending right subtree along each left spine. Popping a key
// exposes the next spine without retaining the entire visited prefix.
// Time: O(h) setup, O(1) amortized next, O(1) has_next, O(n) worst-case drop. Space: O(h).
// Rust focus: Each frame owns a right subtree handle and copies the key before releasing the parent.

use std::cell::RefCell;
use std::rc::Rc;

type Link = Option<Rc<RefCell<TreeNode>>>;

struct BSTIterator {
    stack: Vec<(i32, Link)>,
}

impl BSTIterator {
    fn new(root: Link) -> Self {
        let mut iter = Self { stack: Vec::new() };
        iter.push_left(root);
        iter
    }

    fn push_left(&mut self, mut root: Link) {
        while let Some(node) = root {
            let node = node.borrow();
            self.stack.push((node.val, node.right.clone()));
            root = node.left.clone();
        }
    }

    fn next(&mut self) -> i32 {
        let (key, right) = self.stack.pop().unwrap();
        self.push_left(right);
        key
    }

    fn has_next(&self) -> bool {
        !self.stack.is_empty()
    }
}

impl Drop for BSTIterator {
    fn drop(&mut self) {
        // The caller may stop with an entire right chain still pending.
        let mut pending: Vec<_> = self
            .stack
            .drain(..)
            .filter_map(|(_, right)| right)
            .collect();
        while let Some(node) = pending.pop() {
            if let Some(cell) = Rc::into_inner(node) {
                let node = cell.into_inner();
                pending.extend(node.left.into_iter().chain(node.right));
            }
        }
    }
}
