// 234. Palindrome Linked List
// Idea: Count nodes, reverse the first half and skip any center. Consume both halves in
// lockstep to compare values without recursive list drops.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn is_palindrome(head: Option<Box<ListNode>>) -> bool {
        let mut n = 0;
        let mut cursor = head.as_deref();
        while let Some(node) = cursor {
            n += 1;
            cursor = node.next.as_deref();
        }
        let mut first = None;
        let mut second = head;
        for _ in 0..n / 2 {
            let mut node = second.take().unwrap();
            second = node.next.take();
            node.next = first;
            first = Some(node);
        }
        if n % 2 == 1 {
            second = second.unwrap().next;
        }
        let mut equal = true;
        while let (Some(a), Some(b)) = (first, second) {
            equal &= a.val == b.val;
            first = a.next;
            second = b.next;
        }
        equal
    }
}
