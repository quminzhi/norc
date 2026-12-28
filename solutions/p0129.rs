// 129. Sum Root to Leaf Numbers
// Idea: Carry the decimal prefix to each child and add completed numbers only at leaves.
// Time: O(n). Space: O(h) stack.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn sum_numbers(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn visit(root: &Option<Rc<RefCell<TreeNode>>>, prefix: i32) -> i32 {
            let Some(node) = root else {
                return 0;
            };
            let node = node.borrow();
            let value = prefix * 10 + node.val;
            if node.left.is_none() && node.right.is_none() {
                return value;
            }
            visit(&node.left, value) + visit(&node.right, value)
        }
        visit(&root, 0)
    }
}
