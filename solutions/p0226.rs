// 226. Invert Binary Tree
// Idea: Visit each node once and swap its child handles. The explicit work stack contains
// pending subtrees along one root-to-leaf path.
// Time: O(n). Space: O(h) for tree height h.
// Rust focus: Destructuring &mut *node gives disjoint mutable borrows of the child fields.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        let mut stack: Vec<_> = root.iter().cloned().collect();
        while let Some(handle) = stack.pop() {
            let mut node = handle.borrow_mut();
            let TreeNode { left, right, .. } = &mut *node;
            std::mem::swap(left, right);
            stack.extend(left.iter().chain(right.iter()).cloned());
        }
        root
    }
}
