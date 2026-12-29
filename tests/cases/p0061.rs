struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[track_caller]
fn check(values: Vec<i32>, k: i32, expected: Vec<i32>) {
    let result = Solution::rotate_right(list(&values), k);
    assert_eq!(result, list(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0061")]
fn examples() {
    check(vec![1, 2, 3, 4, 5], 2, vec![4, 5, 1, 2, 3]);
    check(vec![0, 1, 2], 4, vec![2, 0, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0061")]
fn no_change() {
    check(vec![], 3, vec![]);
    check(vec![8], 10, vec![8]);
    check(vec![2, 4], 0, vec![2, 4]);
    check(vec![3, 5, 7], 6, vec![3, 5, 7]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0061")]
fn large_steps_and_duplicates() {
    check(vec![1, 2, 3], 2000000000, vec![2, 3, 1]);
    check(vec![-1, 8, 8, 1], 1, vec![1, -1, 8, 8]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0061")]
fn compare_all_small_offsets_with_slice_rotation() {
    for len in 2..=10 {
        let values: Vec<_> = (0..len as i32).map(|i| i - 3).collect();
        for k in 0..=len * 3 {
            let mut expected = values.clone();
            expected.rotate_right(k % len);
            check(values.clone(), k as i32, expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0061")]
fn maximum_length_with_billion_step_offsets() {
    let values: Vec<_> = (0..500).map(|i| i % 199 - 99).collect();
    for k in [1_000_000_000, 1_000_000_001, 1_999_999_999, 2_000_000_000] {
        let mut expected = values.clone();
        expected.rotate_right(k as usize % values.len());
        let result = Solution::rotate_right(list(&values), k);
        list_support::assert_list(result, &expected);
    }
}
