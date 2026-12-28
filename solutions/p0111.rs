// 111. Minimum Depth of Binary Tree
// Idea: Breadth-first search reaches a leaf with minimum depth first.
// Time: O(n). Space: O(w) queue for maximum level width w.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

impl Solution {
    pub fn min_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let mut queue: VecDeque<_> = root.into_iter().collect();
        let mut depth = 0;
        while !queue.is_empty() {
            depth += 1;
            for _ in 0..queue.len() {
                let node = queue.pop_front().unwrap();
                let node = node.borrow();
                if node.left.is_none() && node.right.is_none() {
                    return depth;
                }
                queue.extend(node.left.iter().chain(&node.right).cloned());
            }
        }
        0
    }
}
