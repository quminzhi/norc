// 99. Recover Binary Search Tree
// Idea: In inorder, swap the larger node of the first inversion with the smaller node of the last inversion.
// Time: O(n). Space: O(h) for tree height h.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn recover_tree(root: &mut Option<Rc<RefCell<TreeNode>>>) {
        let mut stack = Vec::new();
        let mut current = root.clone();
        let mut previous: Option<Rc<RefCell<TreeNode>>> = None;
        let (mut first, mut second) = (None, None);
        loop {
            while let Some(node) = current {
                current = node.borrow().left.clone();
                stack.push(node);
            }
            let Some(node) = stack.pop() else {
                break;
            };
            if let Some(prev) = previous {
                if prev.borrow().val > node.borrow().val {
                    first.get_or_insert(prev);
                    second = Some(node.clone());
                }
            }
            current = node.borrow().right.clone();
            previous = Some(node);
        }
        if let (Some(a), Some(b)) = (first, second) {
            std::mem::swap(&mut a.borrow_mut().val, &mut b.borrow_mut().val);
        }
    }
}
