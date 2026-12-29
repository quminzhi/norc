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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0304")]
fn every_rectangle_of_a_wide_grid() {
    let grid = vec![
        vec![3, 0, -2, 4, -9],
        vec![-3, 7, 0, 1, 9],
        vec![1, -2, 8, 0, 5],
    ];
    let sums = NumMatrix::new(grid.clone());
    for r1 in 0..grid.len() {
        for r2 in r1..grid.len() {
            for c1 in 0..grid[0].len() {
                for c2 in c1..grid[0].len() {
                    let expected: i32 = grid[r1..=r2].iter().flat_map(|row| &row[c1..=c2]).sum();
                    assert_eq!(
                        sums.sum_region(r1 as i32, c1 as i32, r2 as i32, c2 as i32),
                        expected,
                        "({r1},{c1}) to ({r2},{c2})"
                    );
                }
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0304")]
fn single_row_and_column_agree() {
    let row = NumMatrix::new(vec![vec![0, 3, -7, 4, 10]]);
    let column = NumMatrix::new(vec![vec![0], vec![3], vec![-7], vec![4], vec![10]]);
    for (lo, hi, sum) in [
        (0, 4, 10),
        (0, 1, 3),
        (1, 3, 0),
        (2, 2, -7),
        (3, 4, 14),
        (4, 4, 10),
    ] {
        assert_eq!(row.sum_region(0, lo, 0, hi), sum);
        assert_eq!(column.sum_region(lo, 0, hi, 0), sum);
    }
}
