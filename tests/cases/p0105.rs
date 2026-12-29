struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(preorder: Vec<i32>, inorder: Vec<i32>, expected: Tree) {
    let actual = Solution::build_tree(preorder, inorder);
    assert_eq!(levels(&actual), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0105")]
fn two_nonempty_subtrees() {
    check(
        vec![3, 9, 20, 15, 7],
        vec![9, 3, 15, 20, 7],
        tree![3, 9, 20, null, null, 15, 7],
    );
    check(
        vec![0, -3, -2, 4, 2],
        vec![-3, -2, 0, 2, 4],
        tree![0, -3, 4, null, -2, 2],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0105")]
fn left_and_right_chains() {
    check(vec![1, 2, 3], vec![3, 2, 1], tree![1, 2, null, 3]);
    check(vec![1, 2, 3], vec![1, 2, 3], tree![1, null, 2, null, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0105")]
fn single_node() {
    check(vec![-1], vec![-1], tree![-1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0105")]
fn non_bst_traversals_with_late_right_and_left_turns() {
    check(
        vec![3, 8, 4, 0, -2, 7, -8],
        vec![8, 0, 4, 3, 7, -8, -2],
        tree![3, 8, -2, null, 4, 7, null, 0, null, null, -8],
    );
    check(
        vec![0, 3000, -3000],
        vec![3000, 0, -3000],
        tree![0, 3000, -3000],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0105")]
fn round_trip_complete_and_partial_last_levels() {
    fn visit(root: &Tree, inorder: &mut Vec<i32>, preorder: &mut Vec<i32>) {
        if let Some(node) = root {
            let node = node.borrow();
            preorder.push(node.val);
            visit(&node.left, inorder, preorder);
            inorder.push(node.val);
            visit(&node.right, inorder, preorder);
        }
    }
    for n in [2, 6, 7, 8, 63, 100, 3000] {
        let values: Vec<_> = (0..n).map(|i| Some(i - 1500)).collect();
        let root = tree_support::tree(&values);
        let mut inorder = vec![];
        let mut preorder = vec![];
        visit(&root, &mut inorder, &mut preorder);
        check(preorder, inorder, root);
    }
}
