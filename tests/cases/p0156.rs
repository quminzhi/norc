struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(root: Tree, expected: Tree) {
    let actual = Solution::upside_down_binary_tree(root);
    assert_eq!(levels(&actual), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn flip_several_levels() {
    check(tree![1, 2, 3, 4, 5], tree![4, 5, 2, null, null, 3, 1]);
    check(tree![1, 2, 3], tree![2, 3, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn optional_right_siblings() {
    check(tree![1, 2, null, 3], tree![3, null, 2, null, 1]);
    check(tree![1, 2, 3, 4], tree![4, null, 2, 3, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn no_edges() {
    check(None, None);
    check(tree![1], tree![1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn right_siblings_move_to_their_former_neighbors() {
    check(tree![1, 2, null], tree![2, null, 1]);
    check(tree![1, 2, null, 3, 4], tree![3, 4, 2, null, null, null, 1]);
    check(
        tree![1, 2, 3, 4, null, null, null, 5, 6],
        tree![5, 6, 4, null, null, null, 2, 3, 1],
    );
    check(tree![7, 7, 7, 7, 7], tree![7, 7, 7, null, null, 7, 7]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0156")]
fn every_combination_of_optional_siblings() {
    fn node(val: i32, left: Tree, right: Tree) -> Tree {
        Some(Rc::new(RefCell::new(TreeNode { val, left, right })))
    }
    // A left spine 1 -> 2 -> 3 -> 4 becomes a right spine 4 -> 3 -> 2 -> 1.
    for mask in 0..8 {
        let leaf = |bit| {
            if mask & bit == 0 {
                None
            } else {
                tree![10 * bit]
            }
        };
        let root = node(1, node(2, node(3, tree![4], leaf(4)), leaf(2)), leaf(1));
        let expected = node(4, leaf(4), node(3, leaf(2), node(2, leaf(1), tree![1])));
        check(root, expected);
    }
}
