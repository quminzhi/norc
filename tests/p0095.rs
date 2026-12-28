// 95. Unique Binary Search Trees II (Medium)
// https://leetcode.com/problems/unique-binary-search-trees-ii/
//
// Generate every structurally distinct binary search tree with keys 1 through n, using each
// key exactly once in each tree. Return one root per tree, in any order. The input satisfies
// 1 <= n <= 8.

#[cfg(not(feature = "reference"))]
use std::cell::RefCell;
#[cfg(not(feature = "reference"))]
use std::rc::Rc;

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn generate_trees(n: i32) -> Vec<Option<Rc<RefCell<TreeNode>>>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0095.rs");

struct Solution;

#[macro_use]
#[path = "common/tree.rs"]
mod tree_support;
use tree_support::*;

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
