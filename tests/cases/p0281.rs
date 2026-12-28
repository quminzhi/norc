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
