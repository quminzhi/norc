struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(mut root: Tree, expected: &[i32]) {
    Solution::flatten(&mut root);
    let mut cursor = root;
    for &v in expected {
        let node = cursor.expect("chain ended early");
        let node = node.borrow();
        assert_eq!(node.val, v);
        assert!(node.left.is_none(), "unexpected left child at {v}");
        cursor = node.right.clone();
    }
    assert!(cursor.is_none(), "extra node or cycle");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0114")]
fn joins_left_tail_to_right_subtree() {
    check(tree![1, 2, 5, 3, 4, null, 6], &[1, 2, 3, 4, 5, 6]);
    check(tree![1, 2, 3, null, 4, 5], &[1, 2, 4, 3, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0114")]
fn one_sided_and_repeated_values() {
    check(tree![3, 2, null, 1], &[3, 2, 1]);
    check(tree![1, null, 2, null, 2], &[1, 2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0114")]
fn empty_and_singleton() {
    check(None, &[]);
    check(tree![0], &[0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0114")]
fn each_original_node_survives_even_when_payloads_match() {
    fn preorder(root: &Tree, nodes: &mut Vec<Tree>) {
        if let Some(node) = root {
            nodes.push(root.clone());
            let data = node.borrow();
            preorder(&data.left, nodes);
            preorder(&data.right, nodes);
        }
    }
    let mut root = tree![7, 7, 7, null, 7, 7, 7, 7, 7];
    let mut original = vec![];
    preorder(&root, &mut original);
    Solution::flatten(&mut root);
    for expected in original {
        let node = root.expect("missing link");
        assert!(std::rc::Rc::ptr_eq(&node, &expected.unwrap()));
        let data = node.borrow();
        assert_eq!(data.val, 7);
        assert!(data.left.is_none());
        root = data.right.clone();
    }
    assert!(root.is_none());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0114")]
fn several_pending_right_subtrees_and_already_flat_chains() {
    check(
        tree![9, 8, 7, 6, 5, 4, 3, null, 2, 1],
        &[9, 8, 6, 2, 5, 1, 7, 4, 3],
    );
    check(
        tree![-1, null, -2, 0, 3, -4, null, null, 5],
        &[-1, -2, 0, -4, 3, 5],
    );
    check(tree![8, 7, 6, null, 5, null, 4, 3], &[8, 7, 5, 3, 6, 4]);
    for n in [2, 10, 75] {
        check(right_chain(n), &(0..n).collect::<Vec<_>>());
    }
}
