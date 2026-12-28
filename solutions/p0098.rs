// 98. Validate Binary Search Tree
// Idea: Carry strict ancestor bounds down the tree, widening to i64 to admit both i32 extremes.
// Time: O(n). Space: O(h) for tree height h.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        let mut stack = vec![(root, i64::MIN, i64::MAX)];
        while let Some((link, low, high)) = stack.pop() {
            let Some(node) = link else {
                continue;
            };
            let item = node.borrow();
            let val = i64::from(item.val);
            if val <= low || val >= high {
                return false;
            }
            stack.push((item.left.clone(), low, val));
            stack.push((item.right.clone(), val, high));
        }
        true
    }
}
