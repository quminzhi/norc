// 86. Partition List
// Idea: Append each detached node to one of two tails, then concatenate the lists to preserve relative order.
// Time: O(n). Space: O(1) auxiliary.

impl Solution {
    pub fn partition(mut head: Option<Box<ListNode>>, x: i32) -> Option<Box<ListNode>> {
        let (mut smaller, mut other) = (None, None);
        let (mut low, mut high) = (&mut smaller, &mut other);
        while let Some(mut node) = head {
            head = node.next.take();
            if node.val < x {
                low = &mut low.insert(node).next;
            } else {
                high = &mut high.insert(node).next;
            }
        }
        *low = other;
        smaller
    }
}
