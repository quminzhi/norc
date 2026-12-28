// 82. Remove Duplicates from Sorted List II
// Idea: Consume each sorted run and append its node only if the run has length one.
// Time: O(n). Space: O(1) auxiliary.

impl Solution {
    pub fn delete_duplicates(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut result = None;
        let mut tail = &mut result;
        while let Some(mut first) = head {
            head = first.next.take();
            let mut repeated = false;
            while head.as_ref().is_some_and(|node| node.val == first.val) {
                repeated = true;
                head = head.unwrap().next;
            }
            if !repeated {
                tail = &mut tail.insert(first).next;
            }
        }
        result
    }
}
