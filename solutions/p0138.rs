// 138. Copy List with Random Pointer
// Idea: Map each node address to its copy before wiring next and random links in a second pass.
// Time: O(n) expected. Space: O(n) excluding output.

use std::collections::HashMap;

impl Solution {
    pub fn copy_random_list(head: Link) -> Link {
        let mut copies = HashMap::new();
        let mut current = head.clone();
        while let Some(node) = current {
            let item = node.borrow();
            copies.insert(Rc::as_ptr(&node), Node::new(item.val));
            current = item.next.clone();
        }
        let copied = |link: &Link| link.as_ref().map(|node| copies[&Rc::as_ptr(node)].clone());
        let mut current = head.clone();
        while let Some(node) = current {
            let item = node.borrow();
            let mut copy = copies[&Rc::as_ptr(&node)].borrow_mut();
            copy.next = copied(&item.next);
            copy.random = copied(&item.random);
            current = item.next.clone();
        }
        copied(&head)
    }
}
