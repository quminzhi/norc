// 298. Binary Tree Longest Consecutive Sequence
// Idea: Traverse with a stack carrying each path length. Extend the run at a matching child,
// otherwise restart at one.
// Time: O(n). Space: O(h) for tree height h.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn longest_consecutive(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let Some(root) = root else {
            return 0;
        };
        let mut stack = vec![(root, 1)];
        let mut best = 0;
        while let Some((node, len)) = stack.pop() {
            let node = node.borrow();
            best = best.max(len);
            for child in node.left.iter().chain(&node.right) {
                let run = if node.val.checked_add(1) == Some(child.borrow().val) {
                    len + 1
                } else {
                    1
                };
                stack.push((child.clone(), run));
            }
        }
        best
    }
}
