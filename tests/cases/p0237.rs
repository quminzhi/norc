struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[track_caller]
fn check(mut head: Option<Box<ListNode>>, position: usize, expected: Option<Box<ListNode>>) {
    let mut current = head.as_deref_mut().unwrap();
    for _ in 0..position {
        current = current.next.as_deref_mut().unwrap();
    }
    Solution::delete_node(current);
    assert_eq!(head, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0237")]
fn middle_or_penultimate() {
    check(list(&[4, 5, 1, 9]), 1, list(&[4, 1, 9]));
    check(list(&[4, 5, 1, 9]), 2, list(&[4, 5, 9]));
    check(list(&[8, 3, 2]), 1, list(&[8, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0237")]
fn first_node() {
    check(list(&[9, 8]), 0, list(&[8]));
    check(list(&[-5, 1, 0, 2]), 0, list(&[1, 0, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0237")]
fn remove_each_non_tail_position_in_a_mixed_list() {
    let values = [0, -5, 17, -1000, 1000, 42, -7];
    for pos in 0..values.len() - 1 {
        let mut expected = values.to_vec();
        expected.remove(pos);
        check(list(&values), pos, list(&expected));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0237")]
fn delete_before_the_tail_at_different_lengths() {
    for n in 2..=12 {
        let values: Vec<_> = (0..n).collect();
        let mut expected = values.clone();
        let pos = values.len() - 2;
        expected.remove(pos);
        check(list(&values), pos, list(&expected));
    }
}
