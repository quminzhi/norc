struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0086")]
fn preserves_both_relative_orders() {
    assert_eq!(
        Solution::partition(list(&[1, 4, 3, 2, 5, 2]), 3),
        list(&[1, 2, 2, 4, 3, 5])
    );
    assert_eq!(
        Solution::partition(list(&[4, 2, 3, -1, 2, 1]), 2),
        list(&[-1, 1, 4, 2, 3, 2])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0086")]
fn one_side_is_empty() {
    assert_eq!(
        Solution::partition(list(&[0, -2, -1]), 1),
        list(&[0, -2, -1])
    );
    assert_eq!(Solution::partition(list(&[4, 3, 2]), 2), list(&[4, 3, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0086")]
fn empty_singleton_and_pair() {
    assert_eq!(Solution::partition(None, 1), None);
    assert_eq!(Solution::partition(list(&[3]), 3), list(&[3]));
    assert_eq!(Solution::partition(list(&[2, 1]), 2), list(&[1, 2]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0086")]
fn stable_order_with_interleaved_nodes_equal_to_the_pivot() {
    let input = [0, -1, 0, 1, -1, 2, -2, 0];
    let head = list(&input);
    let nodes = list_support::addresses(&head);
    let result = Solution::partition(head, 0);
    // The three pivot nodes have equal values, so compare their order by identity.
    let order = [1, 4, 6, 0, 2, 3, 5, 7];
    assert_eq!(list_support::addresses(&result), order.map(|i| nodes[i]));
    list_support::assert_list(result, &order.map(|i| input[i]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0086")]
fn moving_the_pivot_across_both_extremes() {
    let values = [100, -100, 7, 0, -13, -100, 100, 2, -13, 4, 7];
    for pivot in [-101, -100, -13, 0, 1, 7, 100, 101] {
        let mut expected = values;
        expected.sort_by_key(|&value| value >= pivot);
        list_support::assert_list(Solution::partition(list(&values), pivot), &expected);
    }
}
