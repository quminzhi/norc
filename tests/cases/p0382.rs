#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0382")]
fn one_possible_value() {
    for values in [vec![0], vec![8, 8, 8], vec![-10_000]] {
        let s = Solution::new(list(&values));
        for _ in 0..5 {
            assert_eq!(s.get_random(), values[0]);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0382")]
fn every_distinct_value_is_reachable() {
    use std::collections::BTreeSet;

    for values in [vec![-5, 4, 6], vec![1, 1, 2, 1], vec![10_000, -10_000]] {
        let s = Solution::new(list(&values));
        // Even the least frequent value has probability at least 1/4 per draw.
        let seen: BTreeSet<_> = (0..256).map(|_| s.get_random()).collect();
        assert_eq!(seen, values.into_iter().collect());
    }
}
