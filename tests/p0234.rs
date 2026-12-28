// 234. Palindrome Linked List (Easy)
// https://leetcode.com/problems/palindrome-linked-list/
//
// Decide whether the values in a singly linked list read the same in both directions. The
// list has between 1 and 100,000 nodes, each holding one digit. Aim for linear time and
// constant extra space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_palindrome(head: Option<Box<ListNode>>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0234.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0234")]
fn palindromes() {
    assert!(Solution::is_palindrome(list(&[8])));
    assert!(Solution::is_palindrome(list(&[3, 3])));
    assert!(Solution::is_palindrome(list(&[1, 2, 2, 1])));
    assert!(Solution::is_palindrome(list(&[1, 2, 3, 2, 1])));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0234")]
fn asymmetry() {
    assert!(!Solution::is_palindrome(list(&[1, 2])));
    assert!(!Solution::is_palindrome(list(&[2, 2, 3, 2])));
    assert!(!Solution::is_palindrome(list(&[1, 2, 2, 0])));
}
