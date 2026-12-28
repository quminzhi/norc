// 94. Binary Tree Inorder Traversal
// Idea: Push the left spine, then visit the top node before descending into its right subtree.
// Time: O(n). Space: O(h) auxiliary for tree height h.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn inorder_traversal(mut root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut stack = Vec::new();
        let mut values = Vec::new();
        loop {
            while let Some(node) = root {
                root = node.borrow().left.clone();
                stack.push(node);
            }
            let Some(node) = stack.pop() else {
                break;
            };
            let node = node.borrow();
            values.push(node.val);
            root = node.right.clone();
        }
        values
    }
}
