// 206. Reverse Linked List
// Idea: Detach one node from the remaining list and prepend it to the reversed prefix.
// Time: O(n). Space: O(1).
// Rust focus: Option::take moves the boxed tail out of next and leaves None in its place.

impl Solution {
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut remaining = head;
        let mut reversed = None;
        while let Some(mut node) = remaining {
            remaining = node.next.take();
            node.next = reversed;
            reversed = Some(node);
        }
        reversed
    }
}
