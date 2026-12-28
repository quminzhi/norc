// 284. Peeking Iterator (Medium)
// https://leetcode.com/problems/peeking-iterator/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Wrap a forward integer iterator and support peek, next and has_next. peek returns the next
// value without consuming it. next consumes one value. Neither peek nor next is called when
// empty. Use constant extra memory.

#[cfg(not(feature = "reference"))]
struct PeekingIterator {}
#[cfg(not(feature = "reference"))]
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
#[cfg(feature = "reference")]
include!("../solutions/p0284.rs");

fn check(input: Vec<i32>) {
    let mut it = PeekingIterator::new(input.clone().into_iter());
    for x in input {
        assert!(it.has_next());
        assert_eq!(it.peek(), x);
        assert_eq!(it.peek(), x);
        assert!(it.has_next());
        assert_eq!(it.next(), x);
    }
    assert!(!it.has_next());
    assert!(!it.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0284")]
fn peek_then_consume() {
    check(vec![1, 2, 3]);
    check(vec![4]);
    check(vec![1, 1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0284")]
fn alternating_calls() {
    let mut it = PeekingIterator::new(vec![8, 9, 10].into_iter());
    assert_eq!(it.next(), 8);
    assert_eq!(it.peek(), 9);
    assert_eq!(it.next(), 9);
    assert_eq!(it.next(), 10);
    assert!(!it.has_next());
    check(vec![9, 8, 7, 6, 5]);
    check(vec![1000, 1]);
}
