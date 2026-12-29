struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(mut root: Tree, expected: Tree) {
    Solution::recover_tree(&mut root);
    assert_eq!(levels(&root), levels(&expected));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0099")]
fn neighbors_in_sorted_order() {
    check(tree![1, 3, null, null, 2], tree![3, 1, null, null, 2]);
    check(tree![3, 1, 4, null, null, 2], tree![2, 1, 4, null, null, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0099")]
fn nonadjacent_keys() {
    check(tree![4, 2, 6, 7, 3, 5, 1], tree![4, 2, 6, 1, 3, 5, 7]);
    check(tree![2, 3, 1], tree![2, 1, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0099")]
fn two_nodes_and_extreme_values() {
    check(tree![1, 2], tree![2, 1]);
    check(
        tree![i32::MAX, null, i32::MIN],
        tree![i32::MIN, null, i32::MAX],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0099")]
fn every_pair_of_positions_in_a_full_tree() {
    let correct = [
        Some(0),
        Some(-5),
        Some(5),
        Some(i32::MIN),
        Some(-1),
        Some(1),
        Some(i32::MAX),
    ];
    for i in 0..correct.len() {
        for j in i + 1..correct.len() {
            let mut swapped = correct;
            swapped.swap(i, j);
            check(tree_support::tree(&swapped), tree_support::tree(&correct));
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0099")]
fn restoring_values_keeps_each_original_node_in_place() {
    fn preorder(root: &Tree, nodes: &mut Vec<Tree>) {
        if let Some(node) = root {
            nodes.push(root.clone());
            let data = node.borrow();
            preorder(&data.left, nodes);
            preorder(&data.right, nodes);
        }
    }
    let mut root = tree![4, 5, 6, null, 3, 2];
    let mut before = Vec::new();
    preorder(&root, &mut before);
    Solution::recover_tree(&mut root);
    assert_eq!(levels(&root), levels(&tree![4, 2, 6, null, 3, 5]));
    let mut after = Vec::new();
    preorder(&root, &mut after);
    for (a, b) in before.into_iter().zip(after) {
        assert!(std::rc::Rc::ptr_eq(&a.unwrap(), &b.unwrap()));
    }
}
