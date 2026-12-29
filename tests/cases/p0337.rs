struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0337")]
fn alternative_levels() {
    assert_eq!(Solution::rob(tree![3, 2, 3, null, 3, null, 1]), 7);
    assert_eq!(Solution::rob(tree![3, 4, 5, 1, 3, null, 1]), 9);
    assert_eq!(Solution::rob(tree![6, 1, 1, 5, 5, 5, 5]), 26);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0337")]
fn single_and_skewed() {
    assert_eq!(Solution::rob(tree![0]), 0);
    assert_eq!(Solution::rob(tree![9]), 9);
    assert_eq!(Solution::rob(tree![4, 1, null, 2, null, 3]), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0337")]
fn selecting_different_levels_on_opposite_sides() {
    for (root, want) in [
        (tree![0, 10, 1, 1, 1, 10, 10], 30),
        (tree![3, 1, 8, 9, 9, 2, 2], 26),
        (tree![0, 0, 0, 0, 0, 0, 0], 0),
        (tree![5, 5, 5], 10),
        (tree![10000, 10000, null, 10000], 20000),
    ] {
        assert_eq!(Solution::rob(root), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0337")]
fn exhaustive_independent_sets_on_small_complete_trees() {
    for pattern in 0..128 {
        let money: Vec<i32> = (0..7)
            .map(|i| if pattern & (1 << i) != 0 { 9 } else { 1 })
            .collect();
        let mut best = 0;
        for mask in 0..128 {
            let selected = |i: usize| mask & (1 << i) != 0;
            if (1..7).any(|i| selected(i) && selected((i - 1) / 2)) {
                continue;
            }
            let total: i32 = (0..7).filter(|&i| selected(i)).map(|i| money[i]).sum();
            best = best.max(total);
        }
        let root = tree_support::tree(&money.iter().copied().map(Some).collect::<Vec<_>>());
        assert_eq!(Solution::rob(root), best, "{money:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0337")]
fn maximum_height_increasing_chain() {
    // Taking 1, 3, 5, ..., 9999 attains the upper bound from pairing neighbors.
    assert_eq!(Solution::rob(right_chain(10_000)), 25_000_000);
}
