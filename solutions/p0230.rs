// 230. Kth Smallest Element in a BST
// Idea: Visit nodes in ascending order with an explicit inorder stack. Stop when the kth node
// is popped.
// Time: O(h + k) for height h. Space: O(h).

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
        let mut current = root;
        let mut stack = vec![];
        let mut remaining = k;
        loop {
            while let Some(node) = current {
                current = node.borrow().left.clone();
                stack.push(node);
            }
            let node = stack.pop().unwrap();
            let node = node.borrow();
            remaining -= 1;
            if remaining == 0 {
                return node.val;
            }
            current = node.right.clone();
        }
    }
}
