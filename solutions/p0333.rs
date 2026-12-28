// 333. Largest BST Subtree
// Idea: Postorder returns each valid subtree's minimum, maximum and size. Record the best
// valid size before rejecting a parent.
// Time: O(n). Space: O(h) recursion for height h.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn largest_bst_subtree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn visit(root: Option<Rc<RefCell<TreeNode>>>, best: &mut i32) -> Option<(i64, i64, i32)> {
            let Some(node) = root else {
                return Some((i64::MAX, i64::MIN, 0));
            };
            let node = node.borrow();
            let left = visit(node.left.clone(), best);
            let right = visit(node.right.clone(), best);
            let (lo, lmax, ln) = left?;
            let (rmin, hi, rn) = right?;
            let key = i64::from(node.val);
            if lmax >= key || rmin <= key {
                return None;
            }
            let size = ln + rn + 1;
            *best = (*best).max(size);
            Some((lo.min(key), hi.max(key), size))
        }
        let mut best = 0;
        visit(root, &mut best);
        best
    }
}
