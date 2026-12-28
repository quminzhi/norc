// 19. Remove Nth Node From End of List
// Idea: Measure the list, then replace the link to the target node with its successor.
// Time: O(L) for L nodes. Space: O(1).

impl Solution {
    pub fn remove_nth_from_end(mut head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
        let mut length = 0;
        let mut cursor = head.as_deref();
        while let Some(node) = cursor {
            length += 1;
            cursor = node.next.as_deref();
        }
        let mut link = &mut head;
        for _ in 0..length - n {
            link = &mut link.as_mut().unwrap().next;
        }
        *link = link.take().unwrap().next;
        head
    }
}
