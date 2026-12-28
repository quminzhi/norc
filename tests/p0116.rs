// 116. Populating Next Right Pointers in Each Node (Medium)
// https://leetcode.com/problems/populating-next-right-pointers-in-each-node/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// The input is a perfect binary tree. Every internal node has two children and all leaves are
// at the same depth. Set each node's initially empty next field to the nearest node to its
// right on the same level. Keep the final next link on each level empty. Return the original
// root, preserving node identity, values and child links. Try to use constant extra space
// apart from recursion. Here Link is Option<Rc<RefCell<Node>>>.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn connect(root: Link) -> Link {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0116.rs");

struct Solution;

#[path = "common/next_tree.rs"]
mod nodes;
use nodes::{check, Link};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0116")]
fn empty_and_shallow_trees() {
    check(&[]);
    check(&[Some(-3)]);
    check(&[Some(1), Some(2), Some(3)]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0116")]
fn joins_across_parent_boundaries() {
    check(&(1..=7).map(Some).collect::<Vec<_>>());
    check(&(1..=31).map(Some).collect::<Vec<_>>());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0116")]
fn identity_matters_even_for_equal_values() {
    check(&[Some(0); 15]);
    check(&[Some(-1), Some(-1), Some(1)]);
}
