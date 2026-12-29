// 333. Largest BST Subtree
// Idea: An explicit postorder traversal combines each pair of child summaries into
// a valid (minimum, maximum, size) or None. Track the largest valid size anywhere.
// Time: O(n). Space: O(h) for tree height h.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn largest_bst_subtree(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        enum Step {
            Visit(Option<Rc<RefCell<TreeNode>>>),
            Combine(i64),
        }

        let mut best = 0;
        let mut steps = vec![Step::Visit(root)];
        let mut results = Vec::new();
        while let Some(step) = steps.pop() {
            match step {
                Step::Visit(None) => results.push(Some((i64::MAX, i64::MIN, 0))),
                Step::Visit(Some(node)) => {
                    let node = node.borrow();
                    steps.push(Step::Combine(i64::from(node.val)));
                    steps.push(Step::Visit(node.right.clone()));
                    steps.push(Step::Visit(node.left.clone()));
                }
                Step::Combine(key) => {
                    let right = results.pop().unwrap();
                    let left = results.pop().unwrap();
                    let summary = match (left, right) {
                        (Some((lo, lmax, ln)), Some((rmin, hi, rn)))
                            if lmax < key && key < rmin =>
                        {
                            let size = ln + rn + 1;
                            best = best.max(size);
                            Some((lo.min(key), hi.max(key), size))
                        }
                        _ => None,
                    };
                    results.push(summary);
                }
            }
        }
        best
    }
}
