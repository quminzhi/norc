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
