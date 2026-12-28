struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[macro_use]
#[path = "../common/tree.rs"]
mod tree_support;
use tree_support::*;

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
    let root = Solution::sorted_list_to_bst(list(values));
    assert_eq!(levels(&root).iter().flatten().count(), values.len());
    let mut actual = vec![];
    inspect(&root, &mut actual);
    assert_eq!(actual, values);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0109")]
fn tiny_inputs() {
    check(&[]);
    check(&[1]);
    check(&[1, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0109")]
fn odd_and_even_lengths() {
    check(&[-10, -3, 0, 5, 9]);
    check(&[-8, -5, 0, 2, 3, 13]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0109")]
fn balance_beyond_the_root() {
    check(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
}
