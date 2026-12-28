// 112. Path Sum
// Idea: Carry the remaining sum down each path and accept only at a leaf.
// Time: O(n). Space: O(h) stack.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn has_path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> bool {
        let Some(root) = root else { return false };
        let mut stack = vec![(root, target_sum)];
        while let Some((node, target)) = stack.pop() {
            let node = node.borrow();
            let remaining = target - node.val;
            if node.left.is_none() && node.right.is_none() && remaining == 0 {
                return true;
            }
            for child in node.left.iter().chain(&node.right) {
                stack.push((child.clone(), remaining));
            }
        }
        false
    }
}
