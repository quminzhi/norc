// 92. Reverse Linked List II (Medium)
// https://leetcode.com/problems/reverse-linked-list-ii/
//
// Reverse just the nodes in positions left through right, inclusive, of a singly linked list.
// Positions are one-based with 1 <= left <= right <= length. Keep all other nodes in order
// and return the new head.

#[allow(unused_variables)]
impl Solution {
    pub fn reverse_between(
        head: Option<Box<ListNode>>,
        left: i32,
        right: i32,
    ) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0092.rs");
