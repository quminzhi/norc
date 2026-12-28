// 113. Path Sum II
// Idea: Backtrack along one mutable path, copying it only when a leaf matches.
// Time: O(n + k) for k output values. Space: O(h) excluding output.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> Vec<Vec<i32>> {
        fn visit(
            root: &Option<Rc<RefCell<TreeNode>>>,
            remaining: i32,
            path: &mut Vec<i32>,
            out: &mut Vec<Vec<i32>>,
        ) {
            let Some(root) = root else { return };
            let node = root.borrow();
            path.push(node.val);
            let remaining = remaining - node.val;
            if node.left.is_none() && node.right.is_none() && remaining == 0 {
                out.push(path.clone());
            }
            visit(&node.left, remaining, path, out);
            visit(&node.right, remaining, path, out);
            path.pop();
        }
        let mut paths = Vec::new();
        visit(&root, target_sum, &mut Vec::new(), &mut paths);
        paths
    }
}
