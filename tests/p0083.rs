// 83. Remove Duplicates from Sorted List (Easy)
// https://leetcode.com/problems/remove-duplicates-from-sorted-list/
//
// The input is a singly linked list of up to 300 nodes in nondecreasing order. Collapse each
// group of equal values to a single node. Return the head of the sorted result, with exactly
// one occurrence of every value that appeared in the input.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn delete_duplicates(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0083.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0083")]
fn duplicates_in_the_middle() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 2, 3, 3, 4, 4, 5])),
        list(&[1, 2, 3, 4, 5])
    );
    assert_eq!(
        Solution::delete_duplicates(list(&[-2, -1, -1, -1, 0])),
        list(&[-2, -1, 0])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0083")]
fn repeated_values_at_both_ends() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 1, 1, 2, 3, 4, 4])),
        list(&[1, 2, 3, 4])
    );
    assert_eq!(Solution::delete_duplicates(list(&[3, 3, 3])), list(&[3]));
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 1, 2, 2])),
        list(&[1, 2])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0083")]
fn no_duplicates() {
    assert_eq!(Solution::delete_duplicates(list(&[])), list(&[]));
    assert_eq!(Solution::delete_duplicates(list(&[0])), list(&[0]));
    assert_eq!(
        Solution::delete_duplicates(list(&[-1, 0, 1])),
        list(&[-1, 0, 1])
    );
}
