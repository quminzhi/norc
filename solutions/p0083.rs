// 83. Remove Duplicates from Sorted List
// Idea: Retain each run's first node and splice out consecutive equal successors.
// Time: O(n). Space: O(1) auxiliary.
// Rust focus: as_ref borrows the next node for inspection before take moves it out.

impl Solution {
    pub fn delete_duplicates(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut cursor = &mut head;
        while let Some(node) = cursor {
            while node.next.as_ref().is_some_and(|next| next.val == node.val) {
                node.next = node.next.take().unwrap().next;
            }
            cursor = &mut node.next;
        }
        head
    }
}
