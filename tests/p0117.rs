// 117. Populating Next Right Pointers in Each Node II (Medium)
// https://leetcode.com/problems/populating-next-right-pointers-in-each-node-ii/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// The input is an arbitrary binary tree of up to 6000 nodes. A level may contain gaps of any
// size. Set each node's initially empty next field to the nearest node to its right on the
// same level. Keep the final next link on each level empty. Return the original root,
// preserving node identity, values and child links. Try to use constant extra space apart
// from recursion. Here Link is Option<Rc<RefCell<Node>>>.

#[allow(unused_variables)]
impl Solution {
    pub fn connect(root: Link) -> Link {
        todo!()
    }
}

// Local tests only
include!("cases/p0117.rs");
