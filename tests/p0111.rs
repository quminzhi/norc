// 111. Minimum Depth of Binary Tree (Easy)
// https://leetcode.com/problems/minimum-depth-of-binary-tree/
//
// Return the minimum depth of a binary tree. Measure a path in nodes, starting at the root
// and ending at a leaf with no children. A missing child does not end a path. An empty tree
// has depth zero.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn min_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0111.rs");
