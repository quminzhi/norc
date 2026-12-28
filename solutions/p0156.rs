// 156. Binary Tree Upside Down
// Idea: Walk down the left spine, reattaching the previous right sibling and parent at every step.
// Time: O(n). Space: O(1).

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn upside_down_binary_tree(
        root: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let mut current = root;
        let mut parent = None;
        let mut sibling = None;
        while let Some(node) = current {
            {
                let mut item = node.borrow_mut();
                current = item.left.take();
                let right = item.right.take();
                item.left = sibling;
                item.right = parent;
                sibling = right;
            }
            parent = Some(node);
        }
        parent
    }
}
