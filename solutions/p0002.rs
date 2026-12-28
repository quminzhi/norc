// 2. Add Two Numbers
// Idea: Read both lists from the units digit and append one output digit per carry step.
// Time: O(m + n). Space: O(1) auxiliary, O(max(m, n)) output.

impl Solution {
    pub fn add_two_numbers(
        mut l1: Option<Box<ListNode>>,
        mut l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut result = None;
        let mut tail = &mut result;
        let mut carry = 0;
        while l1.is_some() || l2.is_some() || carry != 0 {
            if let Some(node) = l1 {
                carry += node.val;
                l1 = node.next;
            }
            if let Some(node) = l2 {
                carry += node.val;
                l2 = node.next;
            }
            tail = &mut tail.insert(Box::new(ListNode::new(carry % 10))).next;
            carry /= 10;
        }
        result
    }
}
