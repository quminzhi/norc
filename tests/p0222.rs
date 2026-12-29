// 222. Count Complete Tree Nodes (Medium)
// https://leetcode.com/problems/count-complete-tree-nodes/
//
// Count the nodes in a complete binary tree with at most 50,000 nodes. All levels except
// possibly the last are full, and nodes on the last level are packed to the left. Use
// sublinear time.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn count_nodes(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0222.rs");
