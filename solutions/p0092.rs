// 92. Reverse Linked List II
// Idea: Detach the selected segment, reverse its links, and reconnect the old first node to the suffix.
// Time: O(n). Space: O(1) auxiliary.

impl Solution {
    pub fn reverse_between(
        mut head: Option<Box<ListNode>>,
        left: i32,
        right: i32,
    ) -> Option<Box<ListNode>> {
        let mut start = &mut head;
        for _ in 1..left {
            start = &mut start.as_mut().unwrap().next;
        }
        let mut rest = start.take();
        let mut reversed = None;
        for _ in left..=right {
            let mut node = rest.unwrap();
            rest = node.next.take();
            node.next = reversed;
            reversed = Some(node);
        }
        *start = reversed;
        for _ in left..=right {
            start = &mut start.as_mut().unwrap().next;
        }
        *start = rest;
        head
    }
}
