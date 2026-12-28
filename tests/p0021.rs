// 21. Merge Two Sorted Lists (Easy)
// https://leetcode.com/problems/merge-two-sorted-lists/
//
// Merge two singly linked lists sorted in nondecreasing order. Splice their nodes into one
// nondecreasing list without losing equal values, and return its head. Each input can have 0
// to 50 nodes with values from -100 to 100.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0021.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0021")]
fn empty_lists() {
    assert_eq!(Solution::merge_two_lists(list(&[]), list(&[])), list(&[]));
    assert_eq!(Solution::merge_two_lists(list(&[]), list(&[0])), list(&[0]));
    assert_eq!(
        Solution::merge_two_lists(list(&[-1, 2]), list(&[])),
        list(&[-1, 2])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0021")]
fn merged_order_and_multiplicity() {
    assert_eq!(
        Solution::merge_two_lists(list(&[1, 2, 4]), list(&[1, 3, 4])),
        list(&[1, 1, 2, 3, 4, 4])
    );
    assert_eq!(
        Solution::merge_two_lists(list(&[0, 0]), list(&[0, 0])),
        list(&[0, 0, 0, 0])
    );
    assert_eq!(
        Solution::merge_two_lists(list(&[7, 8]), list(&[-1, 1])),
        list(&[-1, 1, 7, 8])
    );
    assert_eq!(
        Solution::merge_two_lists(list(&[-9, -1, 6]), list(&[-8, -5, 2])),
        list(&[-9, -8, -5, -1, 2, 6])
    );
}
