// 147. Insertion Sort List
// Idea: Move each node into the first sorted link following all smaller or equal values.
// Time: O(n^2) worst case. Space: O(1).

impl Solution {
    pub fn insertion_sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut input = head;
        let mut sorted: Option<Box<ListNode>> = None;
        while let Some(mut node) = input {
            input = node.next.take();
            let mut slot = &mut sorted;
            while slot.as_ref().is_some_and(|item| item.val <= node.val) {
                slot = &mut slot.as_mut().unwrap().next;
            }
            node.next = slot.take();
            *slot = Some(node);
        }
        sorted
    }
}
