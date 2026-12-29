// 111. Minimum Depth of Binary Tree
// Idea: The first leaf in breadth-first order has minimum depth. Release any remaining
// owned branches through the queue so that dropping a deep tree cannot exhaust the stack.
// Time: O(n). Space: O(w) for maximum level width w.
// Rust focus: Rc::into_inner allows dismantling only uniquely owned subtrees.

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
                    while let Some(pending) = queue.pop_front() {
                        if let Some(cell) = Rc::into_inner(pending) {
                            let owned = cell.into_inner();
                            queue.extend(owned.left.into_iter().chain(owned.right));
                        }
                    }
                    return depth;
                }
                queue.extend(node.left.iter().chain(&node.right).cloned());
            }
        }
        0
    }
}
