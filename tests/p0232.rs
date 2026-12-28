// 232. Implement Queue using Stacks (Easy)
// https://leetcode.com/problems/implement-queue-using-stacks/
//
// Use two stacks to implement a FIFO queue. push adds to the back, pop removes and returns
// the front, peek reads the front, and empty reports whether the queue contains no elements.
// Both pop and peek require nonempty input.

#[cfg(not(feature = "reference"))]
struct MyQueue {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl MyQueue {
    fn new() -> Self {
        todo!()
    }
    fn push(&mut self, x: i32) {
        todo!()
    }
    fn pop(&mut self) -> i32 {
        todo!()
    }
    fn peek(&mut self) -> i32 {
        todo!()
    }
    fn empty(&self) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0232.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0232")]
fn first_in_first_out() {
    let mut q = MyQueue::new();
    assert!(q.empty());
    q.push(1);
    q.push(2);
    assert_eq!(q.peek(), 1);
    assert_eq!(q.peek(), 1);
    assert_eq!(q.pop(), 1);
    assert!(!q.empty());
    assert_eq!(q.pop(), 2);
    assert!(q.empty());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0232")]
fn interleaved_batches() {
    let mut q = MyQueue::new();
    q.push(3);
    q.push(3);
    q.push(5);
    assert_eq!(q.pop(), 3);
    q.push(9);
    q.push(8);
    assert_eq!(q.pop(), 3);
    assert_eq!(q.peek(), 5);
    assert_eq!(q.pop(), 5);
    assert_eq!(q.pop(), 9);
    assert_eq!(q.pop(), 8);
    q.push(1);
    assert_eq!(q.peek(), 1);
}
