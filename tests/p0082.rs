// 82. Remove Duplicates from Sorted List II (Medium)
// https://leetcode.com/problems/remove-duplicates-from-sorted-list-ii/
//
// The input is a singly linked list of up to 300 nodes in nondecreasing order. If a value
// occurs more than once, delete every node carrying that value. Return the head of the
// remaining list in sorted order. The result can be empty.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn delete_duplicates(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0082.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn duplicates_in_the_middle() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 2, 3, 3, 4, 4, 5])),
        list(&[1, 2, 5])
    );
    assert_eq!(
        Solution::delete_duplicates(list(&[-2, -1, -1, -1, 0])),
        list(&[-2, 0])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn repeated_values_at_both_ends() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 1, 1, 2, 3, 4, 4])),
        list(&[2, 3])
    );
    assert_eq!(Solution::delete_duplicates(list(&[3, 3, 3])), list(&[]));
    assert_eq!(Solution::delete_duplicates(list(&[1, 1, 2, 2])), list(&[]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn no_duplicates() {
    assert_eq!(Solution::delete_duplicates(list(&[])), list(&[]));
    assert_eq!(Solution::delete_duplicates(list(&[0])), list(&[0]));
    assert_eq!(
        Solution::delete_duplicates(list(&[-1, 0, 1])),
        list(&[-1, 0, 1])
    );
}
