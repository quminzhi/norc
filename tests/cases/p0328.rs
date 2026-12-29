struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{addresses, list, ListNode};

#[track_caller]
fn check(input: Vec<i32>, expected: Vec<i32>) {
    let head = list(&input);
    let before = addresses(&head);
    let order: Vec<_> = (0..input.len())
        .step_by(2)
        .chain((1..input.len()).step_by(2))
        .map(|index| before[index])
        .collect();
    let result = Solution::odd_even_list(head);
    assert_eq!(result, list(&expected));
    assert_eq!(addresses(&result), order, "relink the original nodes");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0328")]
fn short_lists() {
    check(vec![], vec![]);
    check(vec![8], vec![8]);
    check(vec![3, 5], vec![3, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0328")]
fn positions_not_values() {
    check(vec![1, 2, 3, 4, 5], vec![1, 3, 5, 2, 4]);
    check(vec![2, 1, 3, 5, 6, 4], vec![2, 3, 6, 1, 5, 4]);
    check(vec![4, 4, 1, 1], vec![4, 1, 4, 1]);
    check(vec![7; 5], vec![7; 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0328")]
fn alternating_duplicates_need_stable_node_order() {
    check(vec![-1, 0, -1], vec![-1, -1, 0]);
    check(vec![3, 2, 2, 3, 2, 3, 4], vec![3, 2, 2, 4, 2, 3, 3]);
    check(vec![0, -1, 0, -1, 0, -1], vec![0, 0, 0, -1, -1, -1]);
    check(vec![5; 8], vec![5; 8]);
    check(vec![0, 1, 1, 0, 1, 0, 1, 1], vec![0, 1, 1, 1, 1, 0, 0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0328")]
fn long_even_and_odd_lists_relink_without_losing_the_tail() {
    for len in [9999, 10000] {
        let input: Vec<_> = (0..len).collect();
        let head = list(&input);
        let before = addresses(&head);
        let expected: Vec<_> = (0..len).step_by(2).chain((1..len).step_by(2)).collect();
        let order: Vec<_> = expected.iter().map(|&i| before[i as usize]).collect();
        let output = Solution::odd_even_list(head);
        let after = addresses(&output);
        list_support::assert_list(output, &expected);
        assert_eq!(after, order);
    }
}
