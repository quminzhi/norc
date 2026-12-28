// 61. Rotate List
// Idea: Reduce k modulo the list length, detach the final k nodes and append the old prefix.
// Time: O(n). Space: O(1) auxiliary.

impl Solution {
    pub fn rotate_right(mut head: Option<Box<ListNode>>, k: i32) -> Option<Box<ListNode>> {
        let mut length = 0;
        let mut cursor = head.as_deref();
        while let Some(node) = cursor {
            length += 1;
            cursor = node.next.as_deref();
        }
        if length == 0 || k % length == 0 {
            return head;
        }
        let mut split = &mut head;
        for _ in 0..length - k % length {
            split = &mut split.as_mut().unwrap().next;
        }
        let mut suffix = split.take();
        let mut tail = &mut suffix;
        while let Some(node) = tail {
            tail = &mut node.next;
        }
        *tail = head;
        suffix
    }
}
