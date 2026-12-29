struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0206")]
fn empty_and_short() {
    assert_eq!(Solution::reverse_list(list(&[])), list(&[]));
    assert_eq!(Solution::reverse_list(list(&[9])), list(&[9]));
    assert_eq!(Solution::reverse_list(list(&[1, 2])), list(&[2, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0206")]
fn even_odd_and_duplicates() {
    assert_eq!(
        Solution::reverse_list(list(&[1, 2, 3, 4, 5])),
        list(&[5, 4, 3, 2, 1])
    );
    assert_eq!(
        Solution::reverse_list(list(&[-4, 1, 1, 0])),
        list(&[0, 1, 1, -4])
    );
    assert_eq!(Solution::reverse_list(list(&[3, 3, 3])), list(&[3, 3, 3]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0206")]
fn every_short_pattern_of_repeated_values() {
    for mask in 0..128 {
        let mut values: Vec<_> = (0..7)
            .map(|i| if mask & (1 << i) == 0 { -7 } else { 9 })
            .collect();
        let actual = Solution::reverse_list(list(&values));
        values.reverse();
        list_support::assert_list(actual, &values);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0206")]
fn odd_and_even_lengths_near_the_limit() {
    for n in [4999, 5000] {
        let mut values: Vec<_> = (0..n).map(|i| i - 2500).collect();
        let actual = Solution::reverse_list(list(&values));
        values.reverse();
        list_support::assert_list(actual, &values);
    }
}
