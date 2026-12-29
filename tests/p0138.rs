// 138. Copy List with Random Pointer (Medium)
// https://leetcode.com/problems/copy-list-with-random-pointer/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Deep-copy a list of at most 1000 nodes. Alongside next, each node has a random link
// pointing to any node in the list (possibly itself) or None. Preserve all values and both
// kinds of links, including shared destinations. Allocate a distinct copy for every node and
// leave the input unchanged. The next chain terminates. A Link is Option<Rc<RefCell<Node>>>.

#[allow(unused_variables)]
impl Solution {
    pub fn copy_random_list(head: Link) -> Link {
        todo!()
    }
}

// Local tests only
include!("cases/p0138.rs");
