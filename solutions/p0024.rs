// 24. Swap Nodes in Pairs
// Idea: Detach each pair, append its second node before its first, and advance the output link.
// Time: O(n). Space: O(1) auxiliary.

impl Solution {
    pub fn swap_pairs(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut result = None;
        let mut tail = &mut result;
        while let Some(mut first) = head {
            let Some(mut second) = first.next.take() else {
                *tail = Some(first);
                break;
            };
            head = second.next.take();
            let pair = tail.insert(second);
            tail = &mut pair.next.insert(first).next;
        }
        result
    }
}
