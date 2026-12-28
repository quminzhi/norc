// 160. Intersection of Two Linked Lists
// Idea: Switch heads at each list's end. Both cursors traverse equal total lengths before meeting.
// Time: O(m + n). Space: O(1).

use std::rc::Rc;

impl Solution {
    pub fn get_intersection_node(head_a: Link, head_b: Link) -> Link {
        fn advance(current: Link, other: &Link) -> Link {
            match current {
                Some(node) => node.borrow().next.clone(),
                None => other.clone(),
            }
        }
        let mut a = head_a.clone();
        let mut b = head_b.clone();
        while a.as_ref().map(Rc::as_ptr) != b.as_ref().map(Rc::as_ptr) {
            a = advance(a, &head_b);
            b = advance(b, &head_a);
        }
        a
    }
}
