struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0021")]
fn empty_lists() {
    assert_eq!(Solution::merge_two_lists(list(&[]), list(&[])), list(&[]));
    assert_eq!(Solution::merge_two_lists(list(&[]), list(&[0])), list(&[0]));
    assert_eq!(
        Solution::merge_two_lists(list(&[-1, 2]), list(&[])),
        list(&[-1, 2])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0021")]
fn merged_order_and_multiplicity() {
    assert_eq!(
        Solution::merge_two_lists(list(&[1, 2, 4]), list(&[1, 3, 4])),
        list(&[1, 1, 2, 3, 4, 4])
    );
    assert_eq!(
        Solution::merge_two_lists(list(&[0, 0]), list(&[0, 0])),
        list(&[0, 0, 0, 0])
    );
    assert_eq!(
        Solution::merge_two_lists(list(&[7, 8]), list(&[-1, 1])),
        list(&[-1, 1, 7, 8])
    );
    assert_eq!(
        Solution::merge_two_lists(list(&[-9, -1, 6]), list(&[-8, -5, 2])),
        list(&[-9, -8, -5, -1, 2, 6])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0021")]
fn splicing_preserves_every_original_node() {
    for (a, b) in [
        (vec![1, 3, 5], vec![2, 4, 6]),
        (vec![-100, 0, 0, 100], vec![-100, 0, 0, 100]),
        (vec![1], vec![1, 2, 3]),
        (vec![2, 2, 2], vec![]),
        (vec![], vec![-100, 100]),
    ] {
        let (left, right) = (list(&a), list(&b));
        // Keep the address paired with its value, allowing either order for ties.
        let mut nodes = list_support::addresses(&left)
            .into_iter()
            .chain(list_support::addresses(&right))
            .zip(a.iter().chain(&b).copied())
            .collect::<Vec<_>>();
        let result = Solution::merge_two_lists(left, right);
        let mut expected = a;
        expected.extend(b);
        expected.sort_unstable();
        assert_eq!(result, list(&expected));
        let mut merged = list_support::addresses(&result)
            .into_iter()
            .zip(expected)
            .collect::<Vec<_>>();
        nodes.sort_unstable();
        merged.sort_unstable();
        assert_eq!(merged, nodes);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0021")]
fn full_lists_interleave_or_exhaust_one_side() {
    let a: Vec<_> = (-50..50).step_by(2).collect();
    let b: Vec<_> = (-49..50).step_by(2).collect();
    let expected: Vec<_> = (-50..50).collect();
    assert_eq!(
        Solution::merge_two_lists(list(&b), list(&a)),
        list(&expected)
    );
    assert_eq!(
        Solution::merge_two_lists(list(&expected[..50]), list(&expected[50..])),
        list(&expected)
    );
}
