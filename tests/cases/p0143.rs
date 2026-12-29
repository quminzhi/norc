struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{addresses, list, ListNode};

#[track_caller]
fn check(values: &[i32], order: &[usize]) {
    let mut head = list(values);
    let before = addresses(&head);
    let expected_values: Vec<_> = order.iter().map(|&i| values[i]).collect();
    Solution::reorder_list(&mut head);
    let actual_nodes = addresses(&head);
    list_support::assert_list(head, &expected_values);
    assert_eq!(actual_nodes.len(), order.len());
    for (i, &source) in order.iter().enumerate() {
        assert_eq!(
            actual_nodes[i],
            before[source],
            "expected original node {source} at position {i} of {}",
            values.len()
        );
    }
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0143")]
fn repeated_blocks_still_have_a_unique_node_order() {
    check(&[1, 2, 3, 3, 2, 1], &[0, 5, 1, 4, 2, 3]);
    check(&[7; 7], &[0, 6, 1, 5, 2, 4, 3]);
    check(&[1, 1, 2, 2, 3, 3, 4, 4], &[0, 7, 1, 6, 2, 5, 3, 4]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0143")]
fn alternating_ends_in_long_lists() {
    for n in [31, 32, 49_999, 50_000] {
        let values: Vec<_> = (0..n).map(|i| (i % 1000 + 1) as i32).collect();
        let order: Vec<_> = (0..n)
            .map(|i| if i % 2 == 0 { i / 2 } else { n - 1 - i / 2 })
            .collect();
        check(&values, &order);
    }
}
