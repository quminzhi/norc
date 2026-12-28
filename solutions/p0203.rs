// 203. Remove Linked List Elements
// Idea: Keep a mutable cursor at the next output link. Detach each input node and move only
// surviving nodes to the tail.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn remove_elements(head: Option<Box<ListNode>>, val: i32) -> Option<Box<ListNode>> {
        let mut input = head;
        let mut output = None;
        let mut tail = &mut output;
        while let Some(mut node) = input {
            input = node.next.take();
            if node.val != val {
                tail = &mut tail.insert(node).next;
            }
        }
        output
    }
}
