// 129. Sum Root to Leaf Numbers (Medium)
// https://leetcode.com/problems/sum-root-to-leaf-numbers/
//
// Each node of a binary tree holds a decimal digit. Reading from the root to a leaf gives a
// number, possibly with leading zeros. Return the sum of those numbers over all leaves,
// counting each path once. The depth is at most 10 and the sum fits a signed 32-bit integer.

use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_variables)]
impl Solution {
    pub fn sum_numbers(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        todo!()
    }
}

// Local tests only
include!("cases/p0129.rs");
