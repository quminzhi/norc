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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0308")]
fn all_rectangles_after_each_update_on_non_square_grid() {
    let mut grid = [[1, -2, 3, 4], [0, 9, 0, -9], [-6, 8, 2, -1]];
    let mut sums = NumMatrix::new(grid.iter().map(|row| row.to_vec()).collect());
    for (r, c, v) in [
        (0, 3, 0),
        (2, 0, 6),
        (1, 1, -9),
        (1, 1, -9),
        (0, 0, 8),
        (1, 2, -2),
    ] {
        grid[r][c] = v;
        sums.update(r as i32, c as i32, v);
        for top in 0..3 {
            for bottom in top..3 {
                for left in 0..4 {
                    for right in left..4 {
                        let want: i32 = grid[top..=bottom]
                            .iter()
                            .flat_map(|row| &row[left..=right])
                            .sum();
                        assert_eq!(
                            sums.sum_region(top as i32, left as i32, bottom as i32, right as i32),
                            want,
                            "({top},{left}) to ({bottom},{right}) after ({r},{c})={v}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0308")]
fn single_row_and_column_stay_independent() {
    let mut row = NumMatrix::new(vec![vec![0; 5]]);
    let mut col = NumMatrix::new(vec![vec![0]; 5]);
    for (i, v) in [(0, 2), (4, 8), (1, -5), (3, -3), (2, 10)] {
        row.update(0, i, v);
        col.update(i, 0, -v);
    }
    assert_eq!(row.sum_region(0, 0, 0, 4), 12);
    assert_eq!(col.sum_region(0, 0, 4, 0), -12);
    assert_eq!(row.sum_region(0, 1, 0, 3), 2);
    assert_eq!(col.sum_region(1, 0, 3, 0), -2);
}
