// 235. Lowest Common Ancestor of a Binary Search Tree
// Idea: Descend until a key lies between the targets. Keep that node alive and release
// any exclusively owned branches iteratively.
// Time: O(h) search, O(n) including worst-case cleanup. Space: O(1) search, O(h) cleanup.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let x = p?.borrow().val;
        let y = q?.borrow().val;
        let mut answer = root.clone();
        while let Some(node) = &answer {
            let child = {
                let node = node.borrow();
                if node.val > x.max(y) {
                    node.left.clone()
                } else if node.val < x.min(y) {
                    node.right.clone()
                } else {
                    break;
                }
            };
            answer = child;
        }

        // Rc::into_inner stops at the answer and any other shared subtree.
        let mut stack: Vec<_> = root.into_iter().collect();
        while let Some(node) = stack.pop() {
            if let Some(cell) = Rc::into_inner(node) {
                let node = cell.into_inner();
                stack.extend(node.left.into_iter().chain(node.right));
            }
        }
        answer
    }
}
