struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(root: Tree, key: i32, expected: Option<i32>) {
    let mut nodes = Vec::new();
    let mut pending: Vec<_> = root.iter().cloned().collect();
    while let Some(node) = pending.pop() {
        pending.extend(node.borrow().left.clone());
        pending.extend(node.borrow().right.clone());
        nodes.push(node);
    }
    let get = |v: i32| nodes.iter().find(|x| x.borrow().val == v).unwrap().clone();
    let before = levels(&root);
    let result = Solution::inorder_successor(root.clone(), Some(get(key)));
    assert_eq!(levels(&root), before);
    assert_eq!(
        result.as_ref().map(Rc::as_ptr),
        expected.map(|v| Rc::as_ptr(&get(v)))
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0285")]
fn ancestor_and_right_subtree() {
    check(tree![5, 3, 7, 2, 4, 6, 9], 4, Some(5));
    check(tree![5, 3, 7, 2, 4, 6, 9], 5, Some(6));
    check(tree![2, 1, 3], 1, Some(2));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0285")]
fn maximum_and_skewed() {
    check(tree![1], 1, None);
    check(tree![3, 2, 4], 4, None);
    check(tree![3, 2, null, 1], 1, Some(2));
    check(tree![1, null, 7, 2], 1, Some(2));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0285")]
fn every_original_node_in_a_sparse_tree() {
    let root = tree![0, -8, 12, -9, -2, 3, 25, null, null, -7, null, 2, 6, 18];
    let order = [-9, -8, -7, -2, 0, 2, 3, 6, 12, 18, 25];
    for (i, &key) in order.iter().enumerate() {
        check(root.clone(), key, order.get(i + 1).copied());
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0285")]
fn long_climb_or_descent_to_successor() {
    check(tree![9, 1, null, null, 2, null, 3, null, 4], 4, Some(9));
    check(tree![1, null, 9, 8, null, 7, null, 6], 1, Some(6));
    check(tree![-100000, null, 100000], -100000, Some(100000));
    check(tree![0, -1, null, -2, null, -3], 0, None);
}
