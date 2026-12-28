// 114. Flatten Binary Tree to Linked List
// Idea: Splice each left subtree into the right chain, attaching the old right subtree to its rightmost node.
// Time: O(n). Space: O(1).

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn flatten(root: &mut Option<Rc<RefCell<TreeNode>>>) {
        let mut current = root.clone();
        while let Some(node) = current {
            let mut node = node.borrow_mut();
            if let Some(left) = node.left.take() {
                let mut tail = left.clone();
                loop {
                    let next = tail.borrow().right.clone();
                    let Some(next) = next else { break };
                    tail = next;
                }
                tail.borrow_mut().right = node.right.take();
                node.right = Some(left);
            }
            current = node.right.clone();
        }
    }
}
