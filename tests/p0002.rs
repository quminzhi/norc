// 2. Add Two Numbers (Medium)
// https://leetcode.com/problems/add-two-numbers/
//
// Two nonempty singly linked lists store nonnegative integers with the ones digit first. Each
// node holds one decimal digit. Add the values and return the sum in the same representation.
// Each input has 1 to 100 digits with no leading zero unless it represents zero.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn add_two_numbers(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0002.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0002")]
fn same_length() {
    assert_eq!(
        Solution::add_two_numbers(list(&[2, 4, 3]), list(&[5, 6, 4])),
        list(&[7, 0, 8])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[0]), list(&[0])),
        list(&[0])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[7]), list(&[9])),
        list(&[6, 1])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0002")]
fn unequal_lengths_and_carries() {
    assert_eq!(
        Solution::add_two_numbers(list(&[0]), list(&[2, 1])),
        list(&[2, 1])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[8, 1, 2]), list(&[5])),
        list(&[3, 2, 2])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[1]), list(&[9, 9, 9])),
        list(&[0, 0, 0, 1])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[9, 9, 9, 9, 9, 9, 9]), list(&[9, 9, 9, 9])),
        list(&[8, 9, 9, 9, 0, 0, 0, 1])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0002")]
fn longer_than_machine_integers() {
    let mut expected = [0; 101];
    expected[100] = 1;
    assert_eq!(
        Solution::add_two_numbers(list(&[9; 100]), list(&[1])),
        list(&expected)
    );
}
