// 237. Delete Node in a Linked List (Medium)
// https://leetcode.com/problems/delete-node-in-a-linked-list/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// You receive a mutable reference to a non-tail node of a singly linked list with distinct
// values. The head is unavailable. Make the resulting list contain one fewer node, with the
// supplied node's original value removed and every other value in the same order.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn delete_node(node: &mut ListNode) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0237.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

fn check(mut head: Option<Box<ListNode>>, position: usize, expected: Option<Box<ListNode>>) {
    let mut current = head.as_deref_mut().unwrap();
    for _ in 0..position {
        current = current.next.as_deref_mut().unwrap();
    }
    Solution::delete_node(current);
    assert_eq!(head, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0237")]
fn middle_or_penultimate() {
    check(list(&[4, 5, 1, 9]), 1, list(&[4, 1, 9]));
    check(list(&[4, 5, 1, 9]), 2, list(&[4, 5, 9]));
    check(list(&[8, 3, 2]), 1, list(&[8, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0237")]
fn first_node() {
    check(list(&[9, 8]), 0, list(&[8]));
    check(list(&[-5, 1, 0, 2]), 0, list(&[1, 0, 2]));
}
