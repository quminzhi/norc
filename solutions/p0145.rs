// 145. Binary Tree Postorder Traversal
// Idea: Visit root, right, left with a stack, then reverse to obtain left, right, root.
// Time: O(n). Space: O(h) stack, excluding output.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn postorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut stack: Vec<_> = root.into_iter().collect();
        let mut order = Vec::new();
        while let Some(node) = stack.pop() {
            let node = node.borrow();
            order.push(node.val);
            stack.extend(node.left.iter().chain(&node.right).cloned());
        }
        order.reverse();
        order
    }
}
