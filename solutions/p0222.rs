// 222. Count Complete Tree Nodes
// Idea: Compare the leftmost heights of both children. One subtree is perfect, so count it
// directly and recurse into the other.
// Time: O(log^2 n). Space: O(log n) stack.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn count_nodes(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn height(mut node: Option<Rc<RefCell<TreeNode>>>) -> u32 {
            let mut h = 0;
            while let Some(n) = node {
                h += 1;
                node = n.borrow().left.clone();
            }
            h
        }
        let Some(root) = root else {
            return 0;
        };
        let root = root.borrow();
        let (left, right) = (height(root.left.clone()), height(root.right.clone()));
        if left == right {
            (1 << left) + Self::count_nodes(root.right.clone())
        } else {
            (1 << right) + Self::count_nodes(root.left.clone())
        }
    }
}
