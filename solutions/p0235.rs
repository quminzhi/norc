// 235. Lowest Common Ancestor of a Binary Search Tree
// Idea: Descend while both target keys are strictly on the same side. The first key between
// the two bounds is the answer.
// Time: O(h) for tree height h. Space: O(1).

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let x = p.unwrap().borrow().val;
        let y = q.unwrap().borrow().val;
        let mut cursor = root;
        while let Some(node) = cursor {
            let val = node.borrow().val;
            if val > x.max(y) {
                cursor = node.borrow().left.clone();
            } else if val < x.min(y) {
                cursor = node.borrow().right.clone();
            } else {
                return Some(node);
            }
        }
        None
    }
}
