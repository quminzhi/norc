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
