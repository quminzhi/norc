// 285. Inorder Successor in BST
// Idea: Search from the root, saving every strictly larger node before moving left. A smaller
// or equal key rules out its entire left subtree.
// Time: O(h) for tree height h. Space: O(1) auxiliary.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn inorder_successor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let key = p.unwrap().borrow().val;
        let mut best = None;
        let mut cursor = root;
        while let Some(node) = cursor {
            if node.borrow().val > key {
                cursor = node.borrow().left.clone();
                best = Some(node);
            } else {
                cursor = node.borrow().right.clone();
            }
        }
        best
    }
}
