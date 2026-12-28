// 141. Linked List Cycle (Easy)
// https://leetcode.com/problems/linked-list-cycle/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Report whether repeatedly following next can revisit a node. Values may repeat and the
// input may be empty. Preserve all original links and values. Aim for O(1) auxiliary space. A
// Link is Option<Rc<RefCell<ListNode>>>. Nodes expose val and next. The entry index used to
// build test data is hidden from the function.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn has_cycle(head: Link) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0141.rs");

struct Solution;

#[path = "common/shared_list.rs"]
mod shared;
use shared::{Fixture, Link};

fn check(values: &[i32], pos: Option<usize>) {
    let mut fixture = Fixture::default();
    let (head, entry) = fixture.cyclic(values, pos);
    assert_eq!(Solution::has_cycle(head), entry.is_some());
    fixture.assert_unchanged();
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0141")]
fn acyclic_lists_can_repeat_values() {
    check(&[], None);
    check(&[42], None);
    check(&[8, 8, 8, 8, 8], None);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0141")]
fn cycles_beginning_at_head() {
    check(&[9], Some(0));
    check(&[1, 2], Some(0));
    check(&[4, 5, 6, 7, 8], Some(0));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0141")]
fn cycle_after_nonempty_prefix() {
    check(&[3, 2, 0, -4], Some(1));
    check(&[4, 4, 4, 4, 4], Some(3));
    check(&[3, 1, 7], Some(2));
    check(&[1; 1000], Some(337));
}
