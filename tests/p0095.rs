// 95. Unique Binary Search Trees II (Medium)
// https://leetcode.com/problems/unique-binary-search-trees-ii/
//
// Generate every structurally distinct binary search tree with keys 1 through n, using each
// key exactly once in each tree. Return one root per tree, in any order. The input satisfies
// 1 <= n <= 8.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn generate_trees(n: i32) -> Vec<Option<Rc<RefCell<TreeNode>>>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0095.rs");
