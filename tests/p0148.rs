// 148. Sort List (Medium)
// https://leetcode.com/problems/sort-list/
//
// Return the head of the same singly linked list sorted in nondecreasing order. Keep
// duplicates. The list may be empty or have up to 50,000 nodes with values from -100,000
// through 100,000. As an additional challenge, use O(n log n) time and constant extra space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0148.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

fn check(values: &[i32], expected: &[i32]) {
    assert_eq!(
        Solution::sort_list(list(values)),
        list(expected),
        "input: {values:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn short_lists() {
    check(&[], &[]);
    check(&[7], &[7]);
    check(&[2, 1], &[1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn mixed_signs_and_duplicates() {
    check(&[4, 2, 1, 3], &[1, 2, 3, 4]);
    check(&[-1, 5, 3, 4, 0], &[-1, 0, 3, 4, 5]);
    check(&[3, -1, 3, 0, -1], &[-1, -1, 0, 3, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0148")]
fn extremes_and_presorted_lists() {
    check(&[9, 9, 9], &[9, 9, 9]);
    check(&[-4, 0, 2, 5], &[-4, 0, 2, 5]);
    check(&[100000, 1, 0, -100000], &[-100000, 0, 1, 100000]);
}
