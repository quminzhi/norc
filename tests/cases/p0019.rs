struct Solution;

#[path = "../common/list.rs"]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0019")]
fn every_position_of_a_maximum_length_list() {
    let values: Vec<_> = (0..30).collect();
    for n in 1..=values.len() {
        let mut expected = values.clone();
        expected.remove(values.len() - n);
        assert_eq!(
            Solution::remove_nth_from_end(list(&values), n as i32),
            list(&expected),
            "n = {n}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0019")]
fn duplicate_values_are_distinguished_by_position() {
    for (n, expected) in [
        (1, [5, 0, 5, 0]),
        (2, [5, 0, 5, 5]),
        (3, [5, 0, 0, 5]),
        (4, [5, 5, 0, 5]),
        (5, [0, 5, 0, 5]),
    ] {
        assert_eq!(
            Solution::remove_nth_from_end(list(&[5, 0, 5, 0, 5]), n),
            list(&expected)
        );
    }
}
