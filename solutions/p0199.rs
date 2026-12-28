// 199. Binary Tree Right Side View
// Idea: Explore right children first and record the first value encountered at each depth.
// Time: O(n). Space: O(h) stack, excluding output.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn right_side_view(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let Some(root) = root else { return Vec::new() };
        let mut result = Vec::new();
        let mut stack = vec![(root, 0)];
        while let Some((node, depth)) = stack.pop() {
            let node = node.borrow();
            if depth == result.len() {
                result.push(node.val);
            }
            for child in node.left.iter().chain(&node.right) {
                stack.push((child.clone(), depth + 1));
            }
        }
        result
    }
}
