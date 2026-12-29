// 142. Linked List Cycle II (Medium)
// https://leetcode.com/problems/linked-list-cycle-ii/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Return the exact node first revisited by following next, or None if the chain terminates.
// Values may repeat and the input may be empty. Preserve all original links and values. Aim
// for O(1) auxiliary space. A Link is Option<Rc<RefCell<ListNode>>>. Nodes expose val and
// next. The entry index used to build test data is hidden from the function.

#[allow(unused_variables)]
impl Solution {
    pub fn detect_cycle(head: Link) -> Link {
        todo!()
    }
}

// Local tests only
include!("cases/p0142.rs");
