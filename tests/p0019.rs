// 19. Remove Nth Node From End of List (Medium)
// https://leetcode.com/problems/remove-nth-node-from-end-of-list/
//
// Delete the nth node counting from the tail, where n=1 means the last node. Return the
// resulting head, which may change or become empty. The list has between 1 and 30 nodes and n
// is always between 1 and its length.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0019.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0019")]
fn head_and_tail() {
    assert_eq!(Solution::remove_nth_from_end(list(&[1]), 1), list(&[]));
    assert_eq!(Solution::remove_nth_from_end(list(&[1, 2]), 2), list(&[2]));
    assert_eq!(Solution::remove_nth_from_end(list(&[1, 2]), 1), list(&[1]));
    assert_eq!(
        Solution::remove_nth_from_end(list(&[2, 4, 6]), 3),
        list(&[4, 6])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0019")]
fn interior_and_repeated_values() {
    assert_eq!(
        Solution::remove_nth_from_end(list(&[1, 2, 3, 4, 5]), 2),
        list(&[1, 2, 3, 5])
    );
    assert_eq!(
        Solution::remove_nth_from_end(list(&[4, 4, 3, 4]), 3),
        list(&[4, 3, 4])
    );
    assert_eq!(
        Solution::remove_nth_from_end(list(&[2, 3, 3]), 2),
        list(&[2, 3])
    );
}
