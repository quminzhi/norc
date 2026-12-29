struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0203")]
fn removals_at_both_ends() {
    assert_eq!(
        Solution::remove_elements(list(&[1, 2, 6, 3, 4, 5, 6]), 6),
        list(&[1, 2, 3, 4, 5])
    );
    assert_eq!(
        Solution::remove_elements(list(&[4, 4, 2, 4, 3, 4]), 4),
        list(&[2, 3])
    );
    assert_eq!(Solution::remove_elements(list(&[1, 1, 1]), 1), list(&[]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0203")]
fn empty_or_unchanged() {
    assert_eq!(Solution::remove_elements(list(&[]), 0), list(&[]));
    assert_eq!(Solution::remove_elements(list(&[1]), 2), list(&[1]));
    assert_eq!(
        Solution::remove_elements(list(&[3, 3, 2]), 0),
        list(&[3, 3, 2])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0203")]
fn every_placement_of_removals_in_a_short_list() {
    for mask in 0..128 {
        let input: Vec<_> = (1..=7)
            .map(|i| if mask & (1 << (i - 1)) == 0 { i } else { 9 })
            .collect();
        let expected: Vec<_> = input.iter().copied().filter(|&x| x != 9).collect();
        list_support::assert_list(Solution::remove_elements(list(&input), 9), &expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0203")]
fn long_removed_runs_and_long_surviving_runs() {
    let mut values = vec![5; 10_000];
    for i in [31, 4800, 4801, 9999] {
        values[i] = 6;
    }
    for (value, keep, count) in [(5, 6, 4), (6, 5, 9996)] {
        let output = Solution::remove_elements(list(&values), value);
        list_support::assert_list(output, &vec![keep; count]);
    }
}
