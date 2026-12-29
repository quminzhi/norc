struct Solution;

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

#[track_caller]
fn check(values: &[i32]) {
    fn inspect(root: &Tree, inorder: &mut Vec<i32>) -> usize {
        let Some(node) = root else {
            return 0;
        };
        let node = node.borrow();
        let left = inspect(&node.left, inorder);
        inorder.push(node.val);
        let right = inspect(&node.right, inorder);
        assert!(left.abs_diff(right) <= 1, "unbalanced at {}", node.val);
        left.max(right) + 1
    }
    let root = Solution::sorted_array_to_bst(values.to_vec());
    assert_eq!(levels(&root).iter().flatten().count(), values.len());
    let mut actual = vec![];
    inspect(&root, &mut actual);
    assert_eq!(actual, values);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0108")]
fn tiny_inputs() {
    check(&[1]);
    check(&[1, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0108")]
fn odd_and_even_lengths() {
    check(&[-10, -3, 0, 5, 9]);
    check(&[-8, -5, 0, 2, 3, 13]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0108")]
fn balance_beyond_the_root() {
    check(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0108")]
fn lengths_around_complete_levels() {
    for n in [3, 4, 7, 8, 9, 15, 16, 17, 63, 64, 65, 255, 256, 257] {
        let values: Vec<_> = (0..n).map(|x| x * 3 - 250).collect();
        check(&values);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0108")]
fn large_gaps_and_domain_limits() {
    check(&[-10_000, -9999, -9998, -9997, 9999, 10_000]);
    check(&[-10_000, 0, 10_000]);
    let values: Vec<_> = (-10_000..10_000).step_by(2).collect();
    check(&values);
}
