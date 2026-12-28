// 105. Construct Binary Tree from Preorder and Inorder Traversal
// Idea: Preorder descends left. Pop completed ancestors in inorder to find the next right parent.
// Time: O(n). Space: O(h) pending ancestors, excluding the new tree.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn build_tree(preorder: Vec<i32>, inorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        let mut values = preorder.into_iter();
        let mut visits = inorder.into_iter().peekable();
        let root = Rc::new(RefCell::new(TreeNode::new(values.next()?)));
        let mut stack = vec![root.clone()];
        for value in values {
            let child = Rc::new(RefCell::new(TreeNode::new(value)));
            let mut finished = None;
            while let Some(node) = stack.last() {
                if visits.peek() != Some(&node.borrow().val) {
                    break;
                }
                visits.next();
                finished = stack.pop();
            }
            if let Some(parent) = finished {
                parent.borrow_mut().right = Some(child.clone());
            } else {
                stack.last().unwrap().borrow_mut().left = Some(child.clone());
            }
            stack.push(child);
        }
        Some(root)
    }
}
