// 337. House Robber III
// Idea: Process children first. Taking a node forces both children to be skipped, while
// skipping it permits their best choices.
// Time: O(n). Space: O(h) for an explicit stack with tree height h.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn rob(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let mut work = vec![(root, false)];
        let mut scores = Vec::new();
        while let Some((link, visited)) = work.pop() {
            let Some(node) = link else {
                scores.push((0_i32, 0_i32));
                continue;
            };
            if visited {
                let (r_skip, r_take) = scores.pop().unwrap();
                let (l_skip, l_take) = scores.pop().unwrap();
                let skip = l_skip.max(l_take) + r_skip.max(r_take);
                let take = node.borrow().val + l_skip + r_skip;
                scores.push((skip, take));
            } else {
                let mut item = node.borrow_mut();
                let (left, right) = (item.left.take(), item.right.take());
                drop(item);
                work.push((Some(node), true));
                work.push((right, false));
                work.push((left, false));
            }
        }
        let (skip, take) = scores[0];
        skip.max(take)
    }
}
