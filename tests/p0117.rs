// 117. Populating Next Right Pointers in Each Node II (Medium)
// https://leetcode.com/problems/populating-next-right-pointers-in-each-node-ii/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// The input is an arbitrary binary tree of up to 6000 nodes. A level may contain gaps of any
// size. Set each node's initially empty next field to the nearest node to its right on the
// same level. Keep the final next link on each level empty. Return the original root,
// preserving node identity, values and child links. Try to use constant extra space apart
// from recursion. Here Link is Option<Rc<RefCell<Node>>>.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn connect(root: Link) -> Link {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0117.rs");

struct Solution;

#[path = "common/next_tree.rs"]
mod nodes;
use nodes::{check, Link};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0117")]
fn empty_and_shallow_trees() {
    check(&[]);
    check(&[Some(-3)]);
    check(&[Some(1), Some(2), Some(3)]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0117")]
fn gaps_within_and_between_subtrees() {
    check(&[Some(1), Some(2), Some(3), None, Some(4), None, Some(5)]);
    check(&[
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        None,
        None,
        Some(7),
        None,
        Some(8),
        Some(9),
    ]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0117")]
fn single_child_paths_and_duplicate_values() {
    check(&[Some(3), None, Some(3), Some(2), None, None, Some(2)]);
    check(&[Some(4), Some(4), Some(4), None, Some(4), Some(4)]);
}
