struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(n: i32, count: usize) {
    fn inorder(root: &Tree, keys: &mut Vec<i32>) {
        if let Some(node) = root {
            let node = node.borrow();
            inorder(&node.left, keys);
            keys.push(node.val);
            inorder(&node.right, keys);
        }
    }
    let roots = Solution::generate_trees(n);
    assert_eq!(roots.len(), count);
    let mut seen = std::collections::HashSet::new();
    for root in roots {
        assert!(seen.insert(levels(&root)), "duplicate tree");
        let mut keys = vec![];
        inorder(&root, &mut keys);
        assert_eq!(keys, (1..=n).collect::<Vec<_>>());
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0095")]
fn smallest_cases() {
    check(1, 1);
    check(2, 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0095")]
fn all_five_shapes() {
    check(3, 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0095")]
fn no_missing_or_repeated_shapes() {
    check(4, 14);
    check(5, 42);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0095")]
fn larger_catalan_families_have_unique_shapes_and_exact_keys() {
    check(6, 132);
    check(7, 429);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0095")]
fn maximum_size_has_the_expected_distribution_of_roots() {
    check(8, 1_430);
    // For key k there are C(k-1) left shapes and C(8-k) right shapes.
    let mut frequency = [0; 8];
    for root in Solution::generate_trees(8) {
        let key = root.expect("nonempty BST").borrow().val;
        frequency[(key - 1) as usize] += 1;
    }
    assert_eq!(frequency, [429, 132, 84, 70, 70, 84, 132, 429]);
}
