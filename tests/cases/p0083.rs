struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0083")]
fn duplicates_in_the_middle() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 2, 3, 3, 4, 4, 5])),
        list(&[1, 2, 3, 4, 5])
    );
    assert_eq!(
        Solution::delete_duplicates(list(&[-2, -1, -1, -1, 0])),
        list(&[-2, -1, 0])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0083")]
fn repeated_values_at_both_ends() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 1, 1, 2, 3, 4, 4])),
        list(&[1, 2, 3, 4])
    );
    assert_eq!(Solution::delete_duplicates(list(&[3, 3, 3])), list(&[3]));
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 1, 2, 2])),
        list(&[1, 2])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0083")]
fn no_duplicates() {
    assert_eq!(Solution::delete_duplicates(list(&[])), list(&[]));
    assert_eq!(Solution::delete_duplicates(list(&[0])), list(&[0]));
    assert_eq!(
        Solution::delete_duplicates(list(&[-1, 0, 1])),
        list(&[-1, 0, 1])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0083")]
fn distinct_signed_neighbors_survive_runs_of_different_lengths() {
    for a in 1..=4 {
        for b in 1..=4 {
            for c in 1..=4 {
                let input = [
                    vec![-100; a],
                    vec![-1; b],
                    vec![0],
                    vec![1; c],
                    vec![100; 2],
                ]
                .concat();
                list_support::assert_list(
                    Solution::delete_duplicates(list(&input)),
                    &[-100, -1, 0, 1, 100],
                );
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0083")]
fn maximum_length_lists_at_opposite_duplication_rates() {
    let repeated = vec![-100; 300];
    list_support::assert_list(Solution::delete_duplicates(list(&repeated)), &[-100]);
    let pairs: Vec<_> = (-75..75).flat_map(|x| [x, x]).collect();
    let expected: Vec<_> = (-75..75).collect();
    list_support::assert_list(Solution::delete_duplicates(list(&pairs)), &expected);
}
