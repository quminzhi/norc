struct Solution;

#[path = "../common/shared_list.rs"]
mod shared;
use shared::{Fixture, Link};

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0142")]
fn every_cycle_length_with_repeated_values() {
    for len in 2..=18 {
        let values: Vec<_> = (0..len).map(|i| (i % 2) as i32).collect();
        for entry in 0..len {
            check(&values, Some(entry));
        }
        check(&values, None);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0142")]
fn long_tail_with_and_without_a_short_loop() {
    let values = vec![-1; 4096];
    for entry in [None, Some(4095), Some(4094), Some(4091)] {
        check(&values, entry);
    }
}
