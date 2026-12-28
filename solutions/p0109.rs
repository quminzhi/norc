// 109. Convert Sorted List to Binary Search Tree
// Idea: Count the nodes, then consume them in order as each balanced subtree is built.
// Time: O(n). Space: O(log n) stack, excluding output.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn sorted_list_to_bst(head: Option<Box<ListNode>>) -> Option<Rc<RefCell<TreeNode>>> {
        fn build(
            cursor: &mut Option<Box<ListNode>>,
            count: usize,
        ) -> Option<Rc<RefCell<TreeNode>>> {
            if count == 0 {
                return None;
            }
            let left = build(cursor, count / 2);
            let node = cursor.take().unwrap();
            *cursor = node.next;
            let mut root = TreeNode::new(node.val);
            root.left = left;
            root.right = build(cursor, count - count / 2 - 1);
            Some(Rc::new(RefCell::new(root)))
        }
        let mut count = 0;
        let mut cursor = head.as_deref();
        while let Some(node) = cursor {
            count += 1;
            cursor = node.next.as_deref();
        }
        let mut head = head;
        build(&mut head, count)
    }
}
