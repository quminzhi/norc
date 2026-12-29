struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn duplicates_in_the_middle() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 2, 3, 3, 4, 4, 5])),
        list(&[1, 2, 5])
    );
    assert_eq!(
        Solution::delete_duplicates(list(&[-2, -1, -1, -1, 0])),
        list(&[-2, 0])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn repeated_values_at_both_ends() {
    assert_eq!(
        Solution::delete_duplicates(list(&[1, 1, 1, 2, 3, 4, 4])),
        list(&[2, 3])
    );
    assert_eq!(Solution::delete_duplicates(list(&[3, 3, 3])), list(&[]));
    assert_eq!(Solution::delete_duplicates(list(&[1, 1, 2, 2])), list(&[]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn no_duplicates() {
    assert_eq!(Solution::delete_duplicates(list(&[])), list(&[]));
    assert_eq!(Solution::delete_duplicates(list(&[0])), list(&[0]));
    assert_eq!(
        Solution::delete_duplicates(list(&[-1, 0, 1])),
        list(&[-1, 0, 1])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn adjacent_runs_from_absent_through_triplicate() {
    for a in 0..=3 {
        for b in 0..=3 {
            for c in 0..=3 {
                let input = [vec![-100; a], vec![0; b], vec![100; c]].concat();
                let expected: Vec<_> = [(-100, a), (0, b), (100, c)]
                    .into_iter()
                    .filter(|&(_, count)| count == 1)
                    .map(|(value, _)| value)
                    .collect();
                list_support::assert_list(Solution::delete_duplicates(list(&input)), &expected);
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0082")]
fn sole_survivor_in_a_maximum_length_list() {
    for (before, after) in [(0, 299), (2, 297), (151, 148), (299, 0)] {
        let input = [vec![-9; before], vec![0], vec![9; after]].concat();
        list_support::assert_list(Solution::delete_duplicates(list(&input)), &[0]);
    }
}
