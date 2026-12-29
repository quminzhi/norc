#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(root: Tree, expected: &[i32]) {
    let mut iterator = BSTIterator::new(root);
    for &value in expected {
        assert!(iterator.has_next());
        assert!(iterator.has_next());
        assert_eq!(iterator.next(), value);
    }
    assert!(!iterator.has_next());
    assert!(!iterator.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn repeated_queries_do_not_consume_keys() {
    check(tree![7, 3, 15, null, null, 9, 20], &[3, 7, 9, 15, 20]);
    check(tree![1], &[1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn skewed_and_balanced_trees() {
    check(tree![3, 2, null, 1], &[1, 2, 3]);
    check(tree![1, null, 2, null, 3], &[1, 2, 3]);
    check(tree![4, 2, 6, 1, 3, 5, 7], &[1, 2, 3, 4, 5, 6, 7]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn next_without_prior_query() {
    let mut iter = BSTIterator::new(tree![3, 1, 5]);
    assert_eq!(iter.next(), 1);
    assert_eq!(iter.next(), 3);
    assert!(iter.has_next());
    assert_eq!(iter.next(), 5);
    assert!(!iter.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn exhaust_a_deep_left_spine() {
    let mut root = None;
    for val in 0..100_000 {
        let mut node = TreeNode::new(val);
        node.left = root;
        root = Some(Rc::new(RefCell::new(node)));
    }
    let mut iter = BSTIterator::new(root);
    for expected in 0..100_000 {
        assert_eq!(iter.next(), expected);
    }
    assert!(!iter.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn stop_with_a_deep_subtree_pending() {
    let mut iter = BSTIterator::new(right_chain(100_000));
    assert_eq!(iter.next(), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn preserves_a_shared_tree() {
    let root = tree![4, 2, 6, 1, 3, 5, 7];
    let before = levels(&root);
    {
        let mut iter = BSTIterator::new(root.clone());
        assert_eq!(iter.next(), 1);
    }
    assert_eq!(levels(&root), before);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn right_subtrees_can_have_their_own_left_spines() {
    check(
        tree![4, 1, 8, null, 3, 6, 9, 2, null, 5, 7],
        &[1, 2, 3, 4, 5, 6, 7, 8, 9],
    );
    check(
        tree![0, null, 5, 4, null, 3, null, 2, null, 1],
        &[0, 1, 2, 3, 4, 5],
    );
    check(
        tree![8, 1, null, null, 7, 2, null, null, 6],
        &[1, 2, 6, 7, 8],
    );
    check(tree![10_000, 0], &[0, 10_000]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0173")]
fn iterators_over_a_shared_tree_advance_independently() {
    let root = tree![5, 2, 8, 0, 3, 7, 10];
    let before = levels(&root);
    let mut a = BSTIterator::new(root.clone());
    {
        let mut b = BSTIterator::new(root.clone());
        for n in [0, 2, 3] {
            assert_eq!(a.next(), n);
        }
        for n in [0, 2, 3, 5, 7, 8, 10] {
            assert_eq!(b.next(), n);
        }
        assert!(!b.has_next());
    }
    for n in [5, 7, 8, 10] {
        assert_eq!(a.next(), n);
    }
    assert!(!a.has_next());
    assert_eq!(levels(&root), before);
}
