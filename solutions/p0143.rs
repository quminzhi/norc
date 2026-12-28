// 143. Reorder List
// Idea: Split the list, reverse its second half, then weave those nodes into the first half.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn reorder_list(head: &mut Option<Box<ListNode>>) {
        let mut n = 0_usize;
        let mut current = head.as_deref();
        while let Some(node) = current {
            n += 1;
            current = node.next.as_deref();
        }
        let mut split = &mut *head;
        for _ in 0..n.div_ceil(2) {
            split = &mut split.as_mut().unwrap().next;
        }
        let mut second = split.take();
        let mut reversed = None;
        while let Some(mut node) = second {
            second = node.next.take();
            node.next = reversed;
            reversed = Some(node);
        }
        let mut first = head;
        while let Some(mut node) = reversed {
            reversed = node.next.take();
            let left = first.as_mut().unwrap();
            node.next = left.next.take();
            left.next = Some(node);
            first = &mut left.next.as_mut().unwrap().next;
        }
    }
}
