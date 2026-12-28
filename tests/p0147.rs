// 147. Insertion Sort List (Medium)
// https://leetcode.com/problems/insertion-sort-list/
//
// Sort the nodes of a singly linked list in nondecreasing order using insertion sort. Return
// the new head. Preserve all duplicate values. The list has between 1 and 5,000 nodes and
// each value lies between -5,000 and 5,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn insertion_sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0147.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

fn check(values: &[i32], expected: &[i32]) {
    assert_eq!(
        Solution::insertion_sort_list(list(values)),
        list(expected),
        "input: {values:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0147")]
fn short_lists() {
    check(&[7], &[7]);
    check(&[2, 1], &[1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0147")]
fn mixed_signs_and_duplicates() {
    check(&[4, 2, 1, 3], &[1, 2, 3, 4]);
    check(&[-1, 5, 3, 4, 0], &[-1, 0, 3, 4, 5]);
    check(&[3, -1, 3, 0, -1], &[-1, -1, 0, 3, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0147")]
fn extremes_and_presorted_lists() {
    check(&[9, 9, 9], &[9, 9, 9]);
    check(&[-4, 0, 2, 5], &[-4, 0, 2, 5]);
    check(&[5000, 1, 0, -5000], &[-5000, 0, 1, 5000]);
}
