// 236. Lowest Common Ancestor of a Binary Tree
// Idea: Record parent links while traversing the tree. Mark ancestors of p, then ascend from
// q until reaching the first marked node.
// Time: O(n) expected. Space: O(n).

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        use std::collections::{HashMap, HashSet};
        let root = root?;
        let mut parents = HashMap::new();
        let mut stack = vec![root.clone()];
        while let Some(node) = stack.pop() {
            let data = node.borrow();
            for child in data.left.iter().chain(&data.right) {
                parents.insert(child.borrow().val, node.clone());
                stack.push(child.clone());
            }
        }
        let mut ancestors = HashSet::new();
        let mut cursor = p;
        while let Some(node) = cursor {
            let key = node.borrow().val;
            ancestors.insert(key);
            cursor = parents.get(&key).cloned();
        }
        cursor = q;
        while let Some(node) = cursor {
            let key = node.borrow().val;
            if ancestors.contains(&key) {
                return Some(node);
            }
            cursor = parents.get(&key).cloned();
        }
        None
    }
}
