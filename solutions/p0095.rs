// 95. Unique Binary Search Trees II
// Idea: Choose each key as root, pair its possible left and right subtrees, and copy nodes so answers are independent.
// Time: O(n * C_n) for Catalan number C_n. Space: O(n * C_n) including output.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn generate_trees(n: i32) -> Vec<Option<Rc<RefCell<TreeNode>>>> {
        type Link = Option<Rc<RefCell<TreeNode>>>;
        fn make(val: i32, left: Link, right: Link) -> Link {
            Some(Rc::new(RefCell::new(TreeNode { val, left, right })))
        }
        fn copy(tree: &Link) -> Link {
            let node = tree.as_ref()?.borrow();
            make(node.val, copy(&node.left), copy(&node.right))
        }
        fn generate(lo: i32, hi: i32) -> Vec<Link> {
            if lo > hi {
                return vec![None];
            }
            let mut trees = Vec::new();
            for root in lo..=hi {
                let left = generate(lo, root - 1);
                let right = generate(root + 1, hi);
                for a in &left {
                    for b in &right {
                        trees.push(make(root, copy(a), copy(b)));
                    }
                }
            }
            trees
        }
        generate(1, n)
    }
}
