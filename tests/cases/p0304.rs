#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0304")]
fn overlapping_regions() {
    let m = NumMatrix::new(vec![
        vec![3, 0, 1, 4, 2],
        vec![5, 6, 3, 2, 1],
        vec![1, 2, 0, 1, 5],
        vec![4, 1, 0, 1, 7],
        vec![1, 0, 3, 0, 5],
    ]);
    assert_eq!(m.sum_region(2, 1, 4, 3), 8);
    assert_eq!(m.sum_region(1, 1, 2, 2), 11);
    assert_eq!(m.sum_region(1, 2, 2, 4), 12);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0304")]
fn rows_columns_and_cells() {
    let m = NumMatrix::new(vec![vec![-3, 1], vec![4, -5]]);
    assert_eq!(m.sum_region(0, 0, 1, 1), -3);
    assert_eq!(m.sum_region(0, 0, 0, 1), -2);
    assert_eq!(m.sum_region(0, 1, 1, 1), -4);
    assert_eq!(m.sum_region(1, 1, 1, 1), -5);
    assert_eq!(NumMatrix::new(vec![vec![42]]).sum_region(0, 0, 0, 0), 42);
}
