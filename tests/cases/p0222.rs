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
