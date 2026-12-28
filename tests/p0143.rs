// 143. Reorder List (Medium)
// https://leetcode.com/problems/reorder-list/
//
// Rewire a singly linked list in place. The first node is followed by the last, then the
// second, then the next-to-last, and so on until every node has been used once. For example,
// 1 → 2 → 3 → 4 → 5 becomes 1 → 5 → 2 → 4 → 3. Only links may change. Preserve the nodes and
// their values. There are 1 to 50,000 nodes with values from 1 to 1,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn reorder_list(head: &mut Option<Box<ListNode>>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0143.rs");

struct Solution;

#[path = "common/list.rs"]
mod list_support;
use list_support::{addresses, list, ListNode};

fn check(values: &[i32], order: &[usize]) {
    let mut head = list(values);
    let before = addresses(&head);
    let expected_nodes: Vec<_> = order.iter().map(|&i| before[i]).collect();
    let expected_values: Vec<_> = order.iter().map(|&i| values[i]).collect();
    Solution::reorder_list(&mut head);
    assert_eq!(head, list(&expected_values), "values for {values:?}");
    assert_eq!(
        addresses(&head),
        expected_nodes,
        "relink the original nodes for {values:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0143")]
fn short_lists() {
    check(&[1], &[0]);
    check(&[1, 2], &[0, 1]);
    check(&[1, 2, 3], &[0, 2, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0143")]
fn even_and_odd_lengths() {
    check(&[1, 2, 3, 4], &[0, 3, 1, 2]);
    check(&[1, 2, 3, 4, 5], &[0, 4, 1, 3, 2]);
    check(&[1000, 1, 2, 3, 5, 8], &[0, 5, 1, 4, 2, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0143")]
fn equal_values_still_reorder_the_nodes() {
    check(&[7, 7, 7, 7], &[0, 3, 1, 2]);
}
