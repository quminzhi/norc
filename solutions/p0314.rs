// 314. Binary Tree Vertical Order Traversal
// Idea: Carry a column index on a left-first breadth-first traversal. Append values to their
// column and remove columns in index order.
// Time: O(n) expected. Space: O(n).

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn vertical_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let Some(root) = root else { return vec![] };
        let mut queue = std::collections::VecDeque::from([(root, 0_i32)]);
        let mut columns = std::collections::HashMap::<i32, Vec<i32>>::new();
        let (mut low, mut high) = (0, 0);
        while let Some((node, c)) = queue.pop_front() {
            let node = node.borrow();
            columns.entry(c).or_default().push(node.val);
            low = low.min(c);
            high = high.max(c);
            if let Some(left) = node.left.clone() {
                queue.push_back((left, c - 1));
            }
            if let Some(right) = node.right.clone() {
                queue.push_back((right, c + 1));
            }
        }
        (low..=high).map(|c| columns.remove(&c).unwrap()).collect()
    }
}
