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
