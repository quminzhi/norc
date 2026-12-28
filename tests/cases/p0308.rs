#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0308")]
fn interleaved_queries_and_updates() {
    let mut m = NumMatrix::new(vec![
        vec![3, 0, 1, 4, 2],
        vec![5, 6, 3, 2, 1],
        vec![1, 2, 0, 1, 5],
        vec![4, 1, 0, 1, 7],
        vec![1, 0, 3, 0, 5],
    ]);
    assert_eq!(m.sum_region(2, 1, 4, 3), 8);
    m.update(3, 2, 2);
    assert_eq!(m.sum_region(2, 1, 4, 3), 10);
    m.update(3, 2, 2);
    assert_eq!(m.sum_region(3, 2, 3, 2), 2);
    assert_eq!(m.sum_region(1, 1, 2, 2), 11);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0308")]
fn corners_and_singletons() {
    let mut m = NumMatrix::new(vec![vec![-1, 2], vec![1, 4]]);
    m.update(0, 0, -9);
    m.update(1, 1, -1);
    assert_eq!(m.sum_region(0, 0, 1, 1), -7);
    assert_eq!(m.sum_region(0, 1, 1, 1), 1);
    assert_eq!(m.sum_region(0, 0, 0, 1), -7);
    let mut a = NumMatrix::new(vec![vec![1]]);
    a.update(0, 0, 8);
    assert_eq!(a.sum_region(0, 0, 0, 0), 8);
}
