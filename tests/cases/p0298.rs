struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0298")]
fn path_below_root() {
    assert_eq!(
        Solution::longest_consecutive(tree![1, null, 3, 2, 4, null, null, null, 5]),
        3
    );
    assert_eq!(
        Solution::longest_consecutive(tree![2, null, 3, 2, null, 1]),
        2
    );
    assert_eq!(
        Solution::longest_consecutive(tree![9, 1, 1, 2, null, 2, null, 3]),
        3
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0298")]
fn direction_and_ties() {
    assert_eq!(Solution::longest_consecutive(tree![4]), 1);
    assert_eq!(Solution::longest_consecutive(tree![3, 2, 1]), 1);
    assert_eq!(Solution::longest_consecutive(tree![0, 0, 0]), 1);
    assert_eq!(
        Solution::longest_consecutive(tree![-3, -2, -1, null, -1]),
        3
    );
}
