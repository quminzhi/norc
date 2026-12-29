struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0092")]
fn internal_range() {
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3, 4, 5]), 2, 4),
        list(&[1, 4, 3, 2, 5])
    );
    assert_eq!(
        Solution::reverse_between(list(&[-1, 0, 2, 0]), 2, 3),
        list(&[-1, 2, 0, 0])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0092")]
fn touching_endpoints() {
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3]), 1, 2),
        list(&[2, 1, 3])
    );
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3]), 2, 3),
        list(&[1, 3, 2])
    );
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3]), 1, 3),
        list(&[3, 2, 1])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0092")]
fn one_position() {
    assert_eq!(Solution::reverse_between(list(&[5]), 1, 1), list(&[5]));
    assert_eq!(
        Solution::reverse_between(list(&[1, 2, 3]), 2, 2),
        list(&[1, 2, 3])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0092")]
fn every_subrange_preserves_the_surrounding_links() {
    let input = [-4, 9, 0, 2, 3, -8, 7, 5];
    for left in 0..input.len() {
        for right in left..input.len() {
            let mut expected = input;
            expected[left..=right].reverse();
            let result = Solution::reverse_between(list(&input), left as i32 + 1, right as i32 + 1);
            list_support::assert_list(result, &expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0092")]
fn equal_payloads_still_require_the_nodes_to_move() {
    let head = list(&[2, 1, 1, 1, 1, 3]);
    let mut expected = list_support::addresses(&head);
    expected[1..5].reverse();
    let result = Solution::reverse_between(head, 2, 5);
    assert_eq!(list_support::addresses(&result), expected);
    list_support::assert_list(result, &[2, 1, 1, 1, 1, 3]);
}
