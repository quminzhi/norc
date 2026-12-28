// 237. Delete Node in a Linked List
// Idea: Take ownership of the guaranteed successor and move its value and next link into the
// given node.
// Time: O(1). Space: O(1).

impl Solution {
    pub fn delete_node(node: &mut ListNode) {
        *node = *node.next.take().unwrap();
    }
}
