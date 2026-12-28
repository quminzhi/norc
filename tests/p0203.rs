// 203. Remove Linked List Elements (Easy)
// https://leetcode.com/problems/remove-linked-list-elements/
//
// Remove every node whose value equals val from a singly linked list of up to 10,000 nodes.
// Return its new head. Preserve the relative order of the surviving nodes. The input and
// result can both be empty.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn remove_elements(head: Option<Box<ListNode>>, val: i32) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0203.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0203")]
fn removals_at_both_ends() {
    assert_eq!(
        Solution::remove_elements(list(&[1, 2, 6, 3, 4, 5, 6]), 6),
        list(&[1, 2, 3, 4, 5])
    );
    assert_eq!(
        Solution::remove_elements(list(&[4, 4, 2, 4, 3, 4]), 4),
        list(&[2, 3])
    );
    assert_eq!(Solution::remove_elements(list(&[1, 1, 1]), 1), list(&[]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0203")]
fn empty_or_unchanged() {
    assert_eq!(Solution::remove_elements(list(&[]), 0), list(&[]));
    assert_eq!(Solution::remove_elements(list(&[1]), 2), list(&[1]));
    assert_eq!(
        Solution::remove_elements(list(&[3, 3, 2]), 0),
        list(&[3, 3, 2])
    );
}
