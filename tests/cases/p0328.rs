struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{addresses, list, ListNode};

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
