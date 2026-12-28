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
