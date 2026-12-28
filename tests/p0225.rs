// 225. Implement Stack using Queues (Easy)
// https://leetcode.com/problems/implement-stack-using-queues/
//
// Implement a last-in, first-out stack using only the ordinary operations of at most two FIFO
// queues. Support push, pop, top and empty. pop removes the latest element and top reads it
// without removal. Both are called only when nonempty.

#[cfg(not(feature = "reference"))]
struct MyStack {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl MyStack {
    fn new() -> Self {
        todo!()
    }
    fn push(&mut self, x: i32) {
        todo!()
    }
    fn pop(&mut self) -> i32 {
        todo!()
    }
    fn top(&self) -> i32 {
        todo!()
    }
    fn empty(&self) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0225.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0225")]
fn last_in_first_out() {
    let mut s = MyStack::new();
    assert!(s.empty());
    s.push(1);
    s.push(2);
    assert_eq!(s.top(), 2);
    assert_eq!(s.top(), 2);
    assert_eq!(s.pop(), 2);
    assert!(!s.empty());
    assert_eq!(s.pop(), 1);
    assert!(s.empty());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0225")]
fn interleaved_and_repeated_values() {
    let mut s = MyStack::new();
    s.push(3);
    s.push(3);
    s.push(5);
    assert_eq!(s.pop(), 5);
    s.push(8);
    assert_eq!(s.pop(), 8);
    assert_eq!(s.pop(), 3);
    assert_eq!(s.pop(), 3);
    s.push(7);
    assert_eq!(s.top(), 7);
}
