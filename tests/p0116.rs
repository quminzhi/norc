// 116. Populating Next Right Pointers in Each Node (Medium)
// https://leetcode.com/problems/populating-next-right-pointers-in-each-node/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// The input is a perfect binary tree. Every internal node has two children and all leaves are
// at the same depth. Set each node's initially empty next field to the nearest node to its
// right on the same level. Keep the final next link on each level empty. Return the original
// root, preserving node identity, values and child links. Try to use constant extra space
// apart from recursion. Here Link is Option<Rc<RefCell<Node>>>.

#[allow(unused_variables)]
impl Solution {
    pub fn connect(root: Link) -> Link {
        todo!()
    }
}

// Local tests only
include!("cases/p0116.rs");
