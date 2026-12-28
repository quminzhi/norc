#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0303")]
fn overlapping_queries() {
    let a = NumArray::new(vec![-2, 0, 3, -5, 2, -1]);
    assert_eq!(a.sum_range(0, 2), 1);
    assert_eq!(a.sum_range(2, 5), -1);
    assert_eq!(a.sum_range(0, 5), -3);
    assert_eq!(a.sum_range(3, 3), -5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0303")]
fn boundaries() {
    let a = NumArray::new(vec![7]);
    assert_eq!(a.sum_range(0, 0), 7);
    let b = NumArray::new(vec![10, -10, 0]);
    assert_eq!(b.sum_range(0, 2), 0);
    assert_eq!(b.sum_range(1, 2), -10);
}
