// 110. Balanced Binary Tree
// Idea: Compute heights bottom up. Propagate None immediately when either subtree is unbalanced.
// Time: O(n). Space: O(h) stack.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn is_balanced(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        fn height(root: &Option<Rc<RefCell<TreeNode>>>) -> Option<usize> {
            let Some(node) = root else { return Some(0) };
            let node = node.borrow();
            let left = height(&node.left)?;
            let right = height(&node.right)?;
            (left.abs_diff(right) <= 1).then_some(1 + left.max(right))
        }
        height(&root).is_some()
    }
}
