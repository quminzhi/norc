struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0104")]
fn empty_and_singleton() {
    assert_eq!(Solution::max_depth(None), 0);
    assert_eq!(Solution::max_depth(tree![4]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0104")]
fn different_leaf_depths() {
    assert_eq!(Solution::max_depth(tree![3, 9, 20, null, null, 15, 7]), 3);
    assert_eq!(Solution::max_depth(tree![1, 2, 3, 4, 5, null, 6]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0104")]
fn missing_child_is_not_a_leaf() {
    assert_eq!(
        Solution::max_depth(tree![2, null, 3, null, 4, null, 5, null, 6]),
        5
    );
    assert_eq!(Solution::max_depth(tree![1, 2, null, 3]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0104")]
fn nearly_full_and_complete_levels_have_the_same_depth() {
    for depth in 2..=9 {
        for nodes in [1 << (depth - 1), (1 << depth) - 1] {
            assert_eq!(
                Solution::max_depth(tree_support::tree(&vec![Some(-5); nodes])),
                depth
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0104")]
fn maximum_depth_with_only_one_child_per_parent() {
    // Equal payloads make counting distinct values unsuitable.
    let chain: Vec<_> = (0..10_000).flat_map(|_| [Some(0), None]).collect();
    assert_eq!(Solution::max_depth(tree_support::tree(&chain)), 10_000);
}
