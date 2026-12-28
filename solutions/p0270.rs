// 270. Closest Binary Search Tree Value
// Idea: Track the best key on a search path. The subtree farther from the target cannot
// improve on the current key.
// Time: O(h) for tree height h. Space: O(1) auxiliary.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn closest_value(root: Option<Rc<RefCell<TreeNode>>>, target: f64) -> i32 {
        let mut best = root.as_ref().unwrap().borrow().val;
        let mut cursor = root;
        while let Some(node) = cursor {
            let node = node.borrow();
            let x = node.val;
            let d = (x as f64 - target).abs();
            let old = (best as f64 - target).abs();
            if d < old || (d == old && x < best) {
                best = x;
            }
            cursor = if target < x as f64 {
                node.left.clone()
            } else {
                node.right.clone()
            };
        }
        best
    }
}
