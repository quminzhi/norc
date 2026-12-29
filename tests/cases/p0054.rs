struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn square_and_wide() {
    assert_eq!(
        Solution::spiral_order(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]),
        vec![1, 2, 3, 6, 9, 8, 7, 4, 5]
    );
    assert_eq!(
        Solution::spiral_order(vec![
            vec![1, 2, 3, 4],
            vec![5, 6, 7, 8],
            vec![9, 10, 11, 12]
        ]),
        vec![1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn single_row_or_column() {
    assert_eq!(Solution::spiral_order(vec![vec![-3]]), vec![-3]);
    assert_eq!(Solution::spiral_order(vec![vec![2, 1, 0]]), vec![2, 1, 0]);
    assert_eq!(
        Solution::spiral_order(vec![vec![2], vec![1], vec![0]]),
        vec![2, 1, 0]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn narrow_or_tall() {
    assert_eq!(
        Solution::spiral_order(vec![vec![1, 2], vec![3, 4], vec![5, 6]]),
        vec![1, 2, 4, 6, 5, 3]
    );
    assert_eq!(
        Solution::spiral_order(vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
            vec![7, 8, 9],
            vec![10, 11, 12]
        ]),
        vec![1, 2, 3, 6, 9, 12, 11, 10, 7, 4, 5, 8]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn peel_rectangles_by_rotating_the_remaining_rows() {
    for rows in 1..=10 {
        for cols in 1..=10 {
            let matrix: Vec<Vec<i32>> = (0..rows)
                .map(|r| (0..cols).map(|c| r * cols + c).collect())
                .collect();
            let mut remaining = matrix.clone();
            let mut expected = Vec::new();
            while !remaining.is_empty() {
                expected.extend(remaining.remove(0));
                if remaining.is_empty() {
                    break;
                }
                remaining = (0..remaining[0].len())
                    .rev()
                    .map(|column| remaining.iter().map(|row| row[column]).collect())
                    .collect();
            }
            assert_eq!(Solution::spiral_order(matrix), expected, "{rows} x {cols}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0054")]
fn repeated_layers_and_signed_centers() {
    for (rows, cols) in [(2, 9), (3, 7), (8, 3), (10, 10)] {
        let mut matrix = vec![vec![-100; cols]; rows];
        for row in &mut matrix[1..rows - 1] {
            row[1..cols - 1].fill(100);
        }
        let edge = 2 * (rows + cols) - 4;
        let expected = [vec![-100; edge], vec![100; rows * cols - edge]].concat();
        assert_eq!(Solution::spiral_order(matrix), expected);
    }
}
