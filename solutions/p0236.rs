// 236. Lowest Common Ancestor of a Binary Tree
// Idea: Store nodes in breadth-first order with parent indices. The larger index
// cannot be an ancestor of the smaller one, so move it up until the indices meet.
// Time: O(n). Space: O(n).

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>,
        p: Option<Rc<RefCell<TreeNode>>>,
        q: Option<Rc<RefCell<TreeNode>>>,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        let (p, q) = (p?, q?);
        let mut nodes = vec![(root?, 0)];
        let (mut a, mut b) = (None, None);
        let mut i = 0;
        while i < nodes.len() {
            let node = nodes[i].0.clone();
            if Rc::ptr_eq(&node, &p) {
                a = Some(i);
            }
            if Rc::ptr_eq(&node, &q) {
                b = Some(i);
            }
            let node = node.borrow();
            for child in node.left.iter().chain(&node.right) {
                nodes.push((child.clone(), i));
            }
            i += 1;
        }

        let answer = a.zip(b).map(|(mut x, mut y)| {
            while x != y {
                if x > y {
                    x = nodes[x].1;
                } else {
                    y = nodes[y].1;
                }
            }
            nodes[x].0.clone()
        });
        // Each child still has its own handle when its parent is released.
        for (node, _) in nodes {
            drop(node);
        }
        answer
    }
}
