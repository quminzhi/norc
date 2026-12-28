struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

fn check(inorder: Vec<i32>, postorder: Vec<i32>, expected: Tree) {
    let actual = Solution::build_tree(inorder, postorder);
    assert_eq!(levels(&actual), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0106")]
fn two_nonempty_subtrees() {
    check(
        vec![9, 3, 15, 20, 7],
        vec![9, 15, 7, 20, 3],
        tree![3, 9, 20, null, null, 15, 7],
    );
    check(
        vec![-3, -2, 0, 2, 4],
        vec![-2, -3, 2, 4, 0],
        tree![0, -3, 4, null, -2, 2],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0106")]
fn left_and_right_chains() {
    check(vec![3, 2, 1], vec![3, 2, 1], tree![1, 2, null, 3]);
    check(vec![1, 2, 3], vec![3, 2, 1], tree![1, null, 2, null, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0106")]
fn single_node() {
    check(vec![-1], vec![-1], tree![-1]);
}
