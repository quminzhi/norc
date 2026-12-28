// 250. Count Univalue Subtrees
// Idea: In postorder, check both child subtrees and compare their roots to the parent. Count
// a node only if every check succeeds.
// Time: O(n). Space: O(h) stack.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn count_unival_subtrees(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn visit(root: &Option<Rc<RefCell<TreeNode>>>, count: &mut i32) -> bool {
            let Some(node) = root else {
                return true;
            };
            let node = node.borrow();
            let left = visit(&node.left, count);
            let right = visit(&node.right, count);
            let uniform = left
                && right
                && node
                    .left
                    .iter()
                    .chain(&node.right)
                    .all(|c| c.borrow().val == node.val);
            if uniform {
                *count += 1;
            }
            uniform
        }
        let mut count = 0;
        visit(&root, &mut count);
        count
    }
}
