#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0307")]
fn replace_and_restore() {
    let mut a = NumArray::new(vec![1, 3, 5]);
    assert_eq!(a.sum_range(0, 2), 9);
    a.update(1, 2);
    assert_eq!(a.sum_range(0, 2), 8);
    a.update(1, 2);
    assert_eq!(a.sum_range(1, 1), 2);
    a.update(1, 3);
    assert_eq!(a.sum_range(0, 2), 9);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0307")]
fn boundaries_and_negatives() {
    let mut a = NumArray::new(vec![1]);
    a.update(0, -7);
    assert_eq!(a.sum_range(0, 0), -7);
    let mut b = NumArray::new(vec![4, 8, -9, 3]);
    b.update(0, -1);
    b.update(3, 10);
    assert_eq!(b.sum_range(1, 2), -1);
    assert_eq!(b.sum_range(0, 3), 8);
    assert_eq!(b.sum_range(2, 3), 1);
}
