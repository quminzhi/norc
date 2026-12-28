// 101. Symmetric Tree
// Idea: Compare mirrored pairs, matching outer children first and inner children second.
// Time: O(n). Space: O(h) recursion depth.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        fn mirrors(a: &Option<Rc<RefCell<TreeNode>>>, b: &Option<Rc<RefCell<TreeNode>>>) -> bool {
            match (a, b) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.val == b.val && mirrors(&a.left, &b.right) && mirrors(&a.right, &b.left)
                }
                _ => false,
            }
        }
        let Some(root) = root else { return true };
        let root = root.borrow();
        mirrors(&root.left, &root.right)
    }
}
