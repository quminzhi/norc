// 86. Partition List (Medium)
// https://leetcode.com/problems/partition-list/
//
// Rearrange a singly linked list so every node with value strictly below x comes before every
// node with value at least x. Preserve the original relative order within both groups and
// return the new head. The list can be empty.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn partition(head: Option<Box<ListNode>>, x: i32) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0086.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0086")]
fn preserves_both_relative_orders() {
    assert_eq!(
        Solution::partition(list(&[1, 4, 3, 2, 5, 2]), 3),
        list(&[1, 2, 2, 4, 3, 5])
    );
    assert_eq!(
        Solution::partition(list(&[4, 2, 3, -1, 2, 1]), 2),
        list(&[-1, 1, 4, 2, 3, 2])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0086")]
fn one_side_is_empty() {
    assert_eq!(
        Solution::partition(list(&[0, -2, -1]), 1),
        list(&[0, -2, -1])
    );
    assert_eq!(Solution::partition(list(&[4, 3, 2]), 2), list(&[4, 3, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0086")]
fn empty_singleton_and_pair() {
    assert_eq!(Solution::partition(None, 1), None);
    assert_eq!(Solution::partition(list(&[3]), 3), list(&[3]));
    assert_eq!(Solution::partition(list(&[2, 1]), 2), list(&[1, 2]));
}
