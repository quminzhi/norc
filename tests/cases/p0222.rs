struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0222")]
fn complete_levels() {
    assert_eq!(Solution::count_nodes(tree![]), 0);
    assert_eq!(Solution::count_nodes(tree![1]), 1);
    assert_eq!(Solution::count_nodes(tree![1, 2, 3]), 3);
    assert_eq!(Solution::count_nodes(tree![1, 2, 3, 4, 5, 6, 7]), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0222")]
fn partial_last_level() {
    assert_eq!(Solution::count_nodes(tree![3, 3]), 2);
    assert_eq!(Solution::count_nodes(tree![1, 2, 3, 4]), 4);
    assert_eq!(Solution::count_nodes(tree![1, 2, 3, 4, 5, 6]), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0222")]
fn every_last_level_fill_with_equal_keys() {
    for n in 5..=64 {
        let root = tree(&vec![Some(0); n]);
        assert_eq!(Solution::count_nodes(root), n as i32);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0222")]
fn level_transitions_and_largest_allowed_tree() {
    for n in [1022, 1023, 1024, 1025, 50000] {
        let nodes: Vec<_> = (0..n).map(Some).collect();
        assert_eq!(Solution::count_nodes(tree(&nodes)), n);
    }
}
