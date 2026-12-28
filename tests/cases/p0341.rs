#[derive(Debug, PartialEq, Eq)]
pub enum NestedInteger {
    Int(i32),
    List(Vec<NestedInteger>),
}
use NestedInteger::{Int, List};

fn check(values: Vec<NestedInteger>, expected: &[i32]) {
    let mut it = NestedIterator::new(values);
    for &value in expected {
        assert!(it.has_next());
        assert!(it.has_next());
        assert_eq!(it.next(), value);
    }
    assert!(!it.has_next());
    assert!(!it.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0341")]
fn empty_lists_and_repeated_queries() {
    check(vec![], &[]);
    check(vec![List(vec![]), List(vec![List(vec![])])], &[]);
    check(vec![List(vec![]), Int(0), List(vec![])], &[0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0341")]
fn preserve_left_to_right_order() {
    check(
        vec![
            List(vec![Int(1), Int(1)]),
            Int(2),
            List(vec![Int(1), Int(1)]),
        ],
        &[1, 1, 2, 1, 1],
    );
    check(
        vec![Int(1), List(vec![Int(4), List(vec![Int(-6)])])],
        &[1, 4, -6],
    );
    let mut it = NestedIterator::new(vec![List(vec![Int(7)]), Int(-1)]);
    assert_eq!(it.next(), 7);
    assert_eq!(it.next(), -1);
    assert!(!it.has_next());
}
