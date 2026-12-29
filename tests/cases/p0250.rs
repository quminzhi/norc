struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0250")]
fn empty_or_uniform() {
    assert_eq!(Solution::count_unival_subtrees(tree![]), 0);
    assert_eq!(Solution::count_unival_subtrees(tree![5]), 1);
    assert_eq!(Solution::count_unival_subtrees(tree![2, 2, 2, 2]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0250")]
fn nonuniform_ancestors() {
    assert_eq!(
        Solution::count_unival_subtrees(tree![5, 1, 5, 5, 5, null, 5]),
        4
    );
    assert_eq!(Solution::count_unival_subtrees(tree![3, 3, 3, 4]), 2);
    assert_eq!(Solution::count_unival_subtrees(tree![1, null, 2, 2]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0250")]
fn mismatches_below_equal_immediate_children() {
    let root = tree![7, 7, 7, 7, 6, 7, 7];
    assert_eq!(Solution::count_unival_subtrees(root), 5);
    assert_eq!(
        Solution::count_unival_subtrees(tree![-1, -1, -1, null, 0, 0]),
        2
    );
    assert_eq!(
        Solution::count_unival_subtrees(tree![1, 2, 2, 2, 2, 2, 2]),
        6
    );
    assert_eq!(
        Solution::count_unival_subtrees(tree![0, -1, 0, -1, null, 0, 0]),
        5
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0250")]
fn a_chain_counts_only_its_uniform_tail() {
    for tail in 1..=8 {
        let mut nodes = vec![Some(-2), None, Some(3)];
        for _ in 0..tail {
            nodes.extend([None, Some(-2)]);
        }
        assert_eq!(Solution::count_unival_subtrees(tree(&nodes)), tail);
    }
}
