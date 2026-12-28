// 160. Intersection of Two Linked Lists (Easy)
// https://leetcode.com/problems/intersection-of-two-linked-lists/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Given two acyclic linked lists, return their first shared node, or None for disjoint lists.
// Equal values do not imply shared identity. Do not change either list. Aim for linear time
// and constant auxiliary space. A Link is Option<Rc<RefCell<ListNode>>>. Nodes expose val and
// next.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn get_intersection_node(head_a: Link, head_b: Link) -> Link {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0160.rs");

struct Solution;

#[path = "common/shared_list.rs"]
mod shared;
use shared::{Fixture, Link};

fn check(prefix_a: &[i32], prefix_b: &[i32], common: &[i32]) {
    let mut fixture = Fixture::default();
    let shared = fixture.prepend(common, None);
    let a = fixture.prepend(prefix_a, shared.clone());
    let b = fixture.prepend(prefix_b, shared.clone());
    let found = Solution::get_intersection_node(a, b);
    assert!(shared::same(&found, &shared));
    fixture.assert_unchanged();
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0160")]
fn equal_values_in_distinct_nodes() {
    check(&[1], &[1], &[]);
    check(&[2, 3], &[4, 2, 3], &[]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0160")]
fn one_head_is_shared() {
    check(&[], &[], &[1, 2]);
    check(&[], &[1, 2, 3], &[4, 5]);
    check(&[6], &[], &[6]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0160")]
fn shared_suffix_at_different_depths() {
    check(&[4, 1], &[5, 6, 1], &[8, 4, 5]);
    check(&[1; 128], &[1, 1], &[1]);
    check(&[3, 1], &[4, 1], &[1, 1]);
}
