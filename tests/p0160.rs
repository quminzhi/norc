// 160. Intersection of Two Linked Lists (Easy)
// https://leetcode.com/problems/intersection-of-two-linked-lists/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Given two acyclic linked lists, return their first shared node, or None for disjoint lists.
// Equal values do not imply shared identity. Do not change either list. Aim for linear time
// and constant auxiliary space. A Link is Option<Rc<RefCell<ListNode>>>. Nodes expose val and
// next.

#[allow(unused_variables)]
impl Solution {
    pub fn get_intersection_node(head_a: Link, head_b: Link) -> Link {
        todo!()
    }
}

// Local tests only
include!("cases/p0160.rs");
