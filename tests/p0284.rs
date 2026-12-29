// 284. Peeking Iterator (Medium)
// https://leetcode.com/problems/peeking-iterator/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Wrap a forward integer iterator and support peek, next and has_next. peek returns the next
// value without consuming it. next consumes one value. Neither peek nor next is called when
// empty. Use constant extra memory.

struct PeekingIterator {}
#[allow(unused_variables)]
impl PeekingIterator {
    fn new(source: std::vec::IntoIter<i32>) -> Self {
        todo!()
    }
    fn peek(&self) -> i32 {
        todo!()
    }
    fn next(&mut self) -> i32 {
        todo!()
    }
    fn has_next(&self) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0284.rs");
