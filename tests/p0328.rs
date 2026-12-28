// 328. Odd Even Linked List (Medium)
// https://leetcode.com/problems/odd-even-linked-list/
//
// Stable-partition a singly linked list by one-based position. Place nodes at odd positions
// first, followed by nodes at even positions, without changing the order within either group.
// Return the head and reuse the nodes with constant extra space. The list can be empty.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn odd_even_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0328.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

fn check(input: Vec<i32>, expected: Vec<i32>) {
    assert_eq!(Solution::odd_even_list(list(&input)), list(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0328")]
fn short_lists() {
    check(vec![], vec![]);
    check(vec![8], vec![8]);
    check(vec![3, 5], vec![3, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0328")]
fn positions_not_values() {
    check(vec![1, 2, 3, 4, 5], vec![1, 3, 5, 2, 4]);
    check(vec![2, 1, 3, 5, 6, 4], vec![2, 3, 6, 1, 5, 4]);
    check(vec![4, 4, 1, 1], vec![4, 1, 4, 1]);
}
