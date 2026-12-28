// 103. Binary Tree Zigzag Level Order Traversal
// Idea: Use breadth-first order, reversing the values of every other level.
// Time: O(n). Space: O(w) for maximum level width w, excluding output.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

impl Solution {
    pub fn zigzag_level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut queue: VecDeque<_> = root.into_iter().collect();
        let mut result = Vec::new();
        while !queue.is_empty() {
            let mut row = Vec::with_capacity(queue.len());
            for _ in 0..queue.len() {
                let node = queue.pop_front().unwrap();
                let node = node.borrow();
                row.push(node.val);
                queue.extend(node.left.iter().chain(&node.right).cloned());
            }
            if result.len() % 2 == 1 {
                row.reverse();
            }

            result.push(row);
        }
        result
    }
}
