#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0284")]
fn any_subset_of_reads_can_peek() {
    let values = [5, 1, 5, 1000, 1, 1];
    for mask in 0..64 {
        let mut it = PeekingIterator::new(Vec::from(values).into_iter());
        for (i, &v) in values.iter().enumerate() {
            if mask & (1 << i) != 0 {
                assert_eq!(it.peek(), v);
                assert!(it.has_next());
                assert_eq!(it.peek(), v);
            }
            assert_eq!(it.next(), v);
        }
        assert!(!it.has_next());
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0284")]
fn iterators_keep_independent_lookahead() {
    let mut a = PeekingIterator::new(vec![7, 9].into_iter());
    let mut b = PeekingIterator::new(vec![4, 5].into_iter());
    assert_eq!(a.peek(), 7);
    assert_eq!(b.next(), 4);
    assert_eq!(b.peek(), 5);
    assert_eq!(a.next(), 7);
    assert_eq!(a.peek(), 9);
    assert_eq!(b.next(), 5);
    assert!(!b.has_next());
    assert_eq!(a.next(), 9);
    assert!(!a.has_next());
}
