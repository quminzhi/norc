#[track_caller]
fn check(a: Vec<i32>, b: Vec<i32>, expected: &[i32]) {
    let mut it = ZigzagIterator::new(a, b);
    for &v in expected {
        assert!(it.has_next());
        assert!(it.has_next());
        assert_eq!(it.next(), v);
    }
    assert!(!it.has_next());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0281")]
fn different_lengths() {
    check(vec![1, 2], vec![3, 4, 5, 6], &[1, 3, 2, 4, 5, 6]);
    check(vec![9, 8, 7], vec![0], &[9, 0, 8, 7]);
    check(vec![1, 1], vec![2, 2], &[1, 2, 1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0281")]
fn one_empty_input() {
    check(vec![], vec![3, 4], &[3, 4]);
    check(vec![0], vec![], &[0]);
    check(vec![5, 6], vec![], &[5, 6]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0281")]
fn alternating_negative_and_repeated_values() {
    check(vec![-1], vec![-1], &[-1, -1]);
    check(vec![0], vec![-2, 0, -2], &[0, -2, 0, -2]);
    check(vec![3, 4, 5, 6, 7], vec![8, 9], &[3, 8, 4, 9, 5, 6, 7]);
    check(vec![1, 3, 5], vec![2, 4, 6], &[1, 2, 3, 4, 5, 6]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0281")]
fn interleaved_iterators_without_polling() {
    let mut a = ZigzagIterator::new(vec![10, 11], vec![20]);
    let mut b = ZigzagIterator::new(vec![], vec![-2, -3]);
    assert_eq!(a.next(), 10);
    assert_eq!(b.next(), -2);
    assert_eq!(a.next(), 20);
    assert_eq!(a.next(), 11);
    assert!(!a.has_next());
    assert!(b.has_next());
    assert_eq!(b.next(), -3);
    assert!(!b.has_next());
    assert!(!a.has_next());
}
