// 142. Linked List Cycle II
// Idea: After fast and slow cursors meet, walk one from the head and one from the meeting point in lockstep.
// Time: O(n). Space: O(1).

use std::rc::Rc;

impl Solution {
    pub fn detect_cycle(head: Link) -> Link {
        fn next(node: Link) -> Link {
            node?.borrow().next.clone()
        }
        let (mut slow, mut fast) = (head.clone(), head.clone());
        loop {
            slow = next(slow);
            fast = next(next(fast));
            if Rc::ptr_eq(slow.as_ref()?, fast.as_ref()?) {
                break;
            }
        }
        slow = head;
        while !Rc::ptr_eq(slow.as_ref()?, fast.as_ref()?) {
            slow = next(slow);
            fast = next(fast);
        }
        slow
    }
}
