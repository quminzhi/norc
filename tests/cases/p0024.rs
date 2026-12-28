struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{addresses, list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0024")]
fn swap_nodes_even_when_values_match() {
    let head = list(&[8, 8, 2, 3, 5]);
    let before = addresses(&head);
    let after = Solution::swap_pairs(head);
    assert_eq!(after, list(&[8, 8, 3, 2, 5]));
    assert_eq!(
        addresses(&after),
        [before[1], before[0], before[3], before[2], before[4]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0024")]
fn empty_and_short() {
    assert_eq!(Solution::swap_pairs(list(&[])), list(&[]));
    assert_eq!(Solution::swap_pairs(list(&[1])), list(&[1]));
    assert_eq!(Solution::swap_pairs(list(&[1, 2])), list(&[2, 1]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0024")]
fn even_odd_and_duplicate_nodes() {
    assert_eq!(
        Solution::swap_pairs(list(&[1, 2, 3, 4])),
        list(&[2, 1, 4, 3])
    );
    assert_eq!(
        Solution::swap_pairs(list(&[1, 2, 3, 4, 5])),
        list(&[2, 1, 4, 3, 5])
    );
    assert_eq!(
        Solution::swap_pairs(list(&[4, 4, 2, 4])),
        list(&[4, 4, 4, 2])
    );
}
