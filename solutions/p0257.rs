// 257. Binary Tree Paths
// Idea: Append each node to a shared path buffer. Copy only at leaves, then truncate the
// buffer when backtracking.
// Time: O(n + total output length). Space: O(h) beyond output for fixed-width keys.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn binary_tree_paths(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<String> {
        fn visit(
            root: &Option<Rc<RefCell<TreeNode>>>,
            path: &mut String,
            answers: &mut Vec<String>,
        ) {
            let Some(node) = root else { return };
            let node = node.borrow();
            let before = path.len();
            if before > 0 {
                path.push_str("->");
            }
            path.push_str(&node.val.to_string());
            if node.left.is_none() && node.right.is_none() {
                answers.push(path.clone());
            } else {
                visit(&node.left, path, answers);
                visit(&node.right, path, answers);
            }
            path.truncate(before);
        }
        let mut answers = vec![];
        visit(&root, &mut String::new(), &mut answers);
        answers
    }
}
