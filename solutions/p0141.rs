// 141. Linked List Cycle
// Idea: Move one cursor twice as fast. Meeting at the same allocation proves a cycle.
// Time: O(n). Space: O(1).

use std::rc::Rc;

impl Solution {
    pub fn has_cycle(head: Link) -> bool {
        fn next(node: Link) -> Link {
            node?.borrow().next.clone()
        }
        let (mut slow, mut fast) = (head.clone(), head);
        while let Some(ahead) = next(next(fast)) {
            slow = next(slow);
            if slow.as_ref().is_some_and(|node| Rc::ptr_eq(node, &ahead)) {
                return true;
            }
            fast = Some(ahead);
        }
        false
    }
}
