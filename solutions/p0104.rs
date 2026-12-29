// 104. Maximum Depth of Binary Tree
// Idea: Track depth alongside each pending node and keep the largest visited depth.
// Time: O(n). Space: O(h) for tree height h.
// Rust focus: Each cloned Rc shares the child node and can outlive the parent borrow guard.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let Some(root) = root else { return 0 };
        let mut stack = vec![(root, 1)];
        let mut deepest = 0;
        while let Some((node, depth)) = stack.pop() {
            deepest = deepest.max(depth);
            let node = node.borrow();
            for child in node.left.iter().chain(&node.right) {
                stack.push((child.clone(), depth + 1));
            }
        }
        deepest
    }
}
