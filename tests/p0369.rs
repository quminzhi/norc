// 369. Plus One Linked List (Medium)
// https://leetcode.com/problems/plus-one-linked-list/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// A nonempty singly linked list stores a nonnegative integer as decimal digits, most
// significant first. There are no leading zeros except for zero itself. Add one and return
// the head of the result. The number can be too large for machine integers.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn plus_one(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0369.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

fn check(input: Vec<i32>, expected: Vec<i32>) {
    assert_eq!(Solution::plus_one(list(&input)), list(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0369")]
fn no_extra_digit() {
    check(vec![0], vec![1]);
    check(vec![1, 2, 3], vec![1, 2, 4]);
    check(vec![1, 0, 9, 9], vec![1, 1, 0, 0]);
    check(vec![9, 0, 0], vec![9, 0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0369")]
fn grow_a_digit() {
    check(vec![9], vec![1, 0]);
    check(vec![9, 9, 9], vec![1, 0, 0, 0]);
}
