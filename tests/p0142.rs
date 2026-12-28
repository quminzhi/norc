// 142. Linked List Cycle II (Medium)
// https://leetcode.com/problems/linked-list-cycle-ii/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Return the exact node first revisited by following next, or None if the chain terminates.
// Values may repeat and the input may be empty. Preserve all original links and values. Aim
// for O(1) auxiliary space. A Link is Option<Rc<RefCell<ListNode>>>. Nodes expose val and
// next. The entry index used to build test data is hidden from the function.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn detect_cycle(head: Link) -> Link {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0142.rs");

struct Solution;

#[path = "common/shared_list.rs"]
mod shared;
use shared::{Fixture, Link};

fn check(values: &[i32], pos: Option<usize>) {
    let mut fixture = Fixture::default();
    let (head, entry) = fixture.cyclic(values, pos);
    assert!(shared::same(&Solution::detect_cycle(head), &entry));
    fixture.assert_unchanged();
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0142")]
fn acyclic_lists_can_repeat_values() {
    check(&[], None);
    check(&[42], None);
    check(&[8, 8, 8, 8, 8], None);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0142")]
fn cycles_beginning_at_head() {
    check(&[9], Some(0));
    check(&[1, 2], Some(0));
    check(&[4, 5, 6, 7, 8], Some(0));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0142")]
fn cycle_after_nonempty_prefix() {
    check(&[3, 2, 0, -4], Some(1));
    check(&[4, 4, 4, 4, 4], Some(3));
    check(&[3, 1, 7], Some(2));
    check(&[1; 1000], Some(337));
}
