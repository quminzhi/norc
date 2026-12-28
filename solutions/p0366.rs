// 366. Find Leaves of Binary Tree
// Idea: Each leaf belongs to round zero. A parent is removed one round after its last child
// disappears.
// Time: O(n). Space: O(h) recursion beyond output, h is the tree height.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn find_leaves(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        fn height(root: Option<Rc<RefCell<TreeNode>>>, rounds: &mut Vec<Vec<i32>>) -> usize {
            let Some(node) = root else {
                return 0;
            };
            let node = node.borrow();
            let left = height(node.left.clone(), rounds);
            let right = height(node.right.clone(), rounds);
            let round = left.max(right);
            if round == rounds.len() {
                rounds.push(vec![]);
            }
            rounds[round].push(node.val);
            round + 1
        }
        let mut rounds = vec![];
        height(root, &mut rounds);
        rounds
    }
}
