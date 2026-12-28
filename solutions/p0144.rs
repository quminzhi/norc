// 144. Binary Tree Preorder Traversal
// Idea: Push right before left so the stack visits each parent before its left and right subtrees.
// Time: O(n). Space: O(h) stack, excluding output.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn preorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut stack: Vec<_> = root.into_iter().collect();
        let mut order = Vec::new();
        while let Some(node) = stack.pop() {
            let node = node.borrow();
            order.push(node.val);
            stack.extend(node.right.iter().chain(&node.left).cloned());
        }
        order
    }
}
