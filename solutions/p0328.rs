// 328. Odd Even Linked List
// Idea: Detach nodes in order, alternate between two tail links, then attach the even chain
// to the odd chain.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn odd_even_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let (mut odd, mut even) = (None, None);
        let (mut odd_tail, mut even_tail) = (&mut odd, &mut even);
        let mut remaining = head;
        let mut is_odd = true;
        while let Some(mut node) = remaining {
            remaining = node.next.take();
            if is_odd {
                odd_tail = &mut odd_tail.insert(node).next;
            } else {
                even_tail = &mut even_tail.insert(node).next;
            }
            is_odd = !is_odd;
        }
        *odd_tail = even;
        odd
    }
}
