// 369. Plus One Linked List
// Idea: Reverse the chain, propagate a carry through the least significant digits and reverse
// the updated nodes back.
// Time: O(n). Space: O(1) excluding a possible new digit.

impl Solution {
    pub fn plus_one(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        fn reverse(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
            let mut reversed = None;
            while let Some(mut node) = head {
                head = node.next.take();
                node.next = reversed;
                reversed = Some(node);
            }
            reversed
        }
        let mut digits = reverse(head);
        let mut link = &mut digits;
        while let Some(node) = link {
            if node.val < 9 {
                node.val += 1;
                break;
            }
            node.val = 0;
            if node.next.is_none() {
                node.next = Some(Box::new(ListNode::new(1)));
                break;
            }
            link = &mut node.next;
        }
        reverse(digits)
    }
}
