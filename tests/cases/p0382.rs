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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0382")]
fn independent_samplers_do_not_mix_lists() {
    let negative = Solution::new(list(&[-7, -1, -3, -5]));
    let positive = Solution::new(list(&[10, 20, 30, 40, 50]));
    for _ in 0..100 {
        assert!([-1, -3, -5, -7].contains(&negative.get_random()));
        assert!([10, 20, 30, 40, 50].contains(&positive.get_random()));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0382")]
fn duplicate_nodes_contribute_individual_weight() {
    // Seven nodes hold 4, only one holds 9. A wide margin distinguishes
    // sampling nodes from sampling the two distinct values equally.
    let sampler = Solution::new(list(&[4, 4, 4, 9, 4, 4, 4, 4]));
    let mut rare = 0;
    for _ in 0..2048 {
        match sampler.get_random() {
            4 => {}
            9 => rare += 1,
            x => panic!("value {x} missing from the list"),
        }
    }
    assert!((1..512).contains(&rare), "rare node selected {rare} times");
}
