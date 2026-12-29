struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn empty_and_singleton() {
    assert_eq!(Solution::min_depth(None), 0);
    assert_eq!(Solution::min_depth(tree![4]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn different_leaf_depths() {
    assert_eq!(Solution::min_depth(tree![3, 9, 20, null, null, 15, 7]), 2);
    assert_eq!(Solution::min_depth(tree![1, 2, 3, 4, 5, null, 6]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn missing_child_is_not_a_leaf() {
    assert_eq!(
        Solution::min_depth(tree![2, null, 3, null, 4, null, 5, null, 6]),
        5
    );
    assert_eq!(Solution::min_depth(tree![1, 2, null, 3]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn shallow_leaf_next_to_deep_branch() {
    let root = tree![0, 0, 1].unwrap();
    let mut tail = root.borrow().left.clone().unwrap();
    for _ in 3..100_000 {
        let next = Rc::new(RefCell::new(TreeNode::new(0)));
        tail.borrow_mut().left = Some(next.clone());
        tail = next;
    }
    drop(tail);
    assert_eq!(Solution::min_depth(Some(root)), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn retains_shared_branches() {
    let root = tree![1, 2, 3, 4, 5];
    let before = levels(&root);
    assert_eq!(Solution::min_depth(root.clone()), 2);
    assert_eq!(levels(&root), before);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn first_leaf_moves_down_when_the_last_parent_gains_one_child() {
    for depth in 2..=10 {
        // With only one child missing, every node above this level has a child.
        let nodes = (1 << depth) - 2;
        for (size, expected) in [(nodes - 1, depth - 1), (nodes, depth), (nodes + 1, depth)] {
            let root = tree_support::tree(&vec![Some(1); size]);
            assert_eq!(Solution::min_depth(root), expected, "nodes={size}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0111")]
fn nearest_leaf_alternates_between_left_and_right() {
    assert_eq!(Solution::min_depth(tree![1, 2, 3, null, 4]), 2);
    assert_eq!(Solution::min_depth(tree![1, 2, 3, null, null, 4]), 2);
    assert_eq!(Solution::min_depth(tree![1, 2, 3, null, 4, 5, null, 6]), 3);
    assert_eq!(
        Solution::min_depth(tree![1, 2, 3, null, 4, 5, null, null, null, 6]),
        3
    );
    assert_eq!(
        Solution::min_depth(tree![1, null, 2, 3, null, null, 4, 5]),
        5
    );
}
