struct Solution;

#[track_caller]
fn check(mut matrix: Vec<Vec<i32>>, expected: Vec<Vec<i32>>) {
    Solution::rotate(&mut matrix);
    assert_eq!(matrix, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0048")]
fn odd_side_length() {
    check(vec![vec![1]], vec![vec![1]]);
    check(
        vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]],
        vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0048")]
fn even_side_length() {
    check(vec![vec![1, 2], vec![3, 4]], vec![vec![3, 1], vec![4, 2]]);
    check(
        vec![
            vec![5, 1, 9, 11],
            vec![2, 4, 8, 10],
            vec![13, 3, 6, 7],
            vec![15, 14, 12, 16],
        ],
        vec![
            vec![15, 13, 2, 5],
            vec![14, 3, 4, 1],
            vec![12, 6, 8, 9],
            vec![16, 7, 10, 11],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0048")]
fn repeated_and_negative_values() {
    check(
        vec![vec![-1, -1], vec![0, 2]],
        vec![vec![0, -1], vec![2, -1]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0048")]
fn each_cell_moves_clockwise_for_all_side_lengths() {
    for n in 1..=20 {
        let mut matrix: Vec<Vec<_>> = (0..n)
            .map(|r| (0..n).map(|c| (r * n + c) as i32 - 200).collect())
            .collect();
        let original = matrix.clone();
        Solution::rotate(&mut matrix);
        assert_eq!(matrix.len(), n);
        for (c, row) in matrix.iter().enumerate() {
            assert_eq!(row.len(), n);
            for (r, cell) in row.iter().rev().enumerate() {
                assert_eq!(*cell, original[r][c], "n={n} source=({r}, {c})");
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0048")]
fn four_rotations_restore_an_asymmetric_sparse_matrix() {
    for n in [5, 6, 9, 20] {
        let mut matrix = vec![vec![0; n]; n];
        matrix[0][1] = 1000;
        matrix[1][n - 1] = -1000;
        matrix[n - 1][2] = 1000;
        let original = matrix.clone();
        Solution::rotate(&mut matrix);
        assert_eq!(matrix[1][n - 1], 1000);
        assert_eq!(matrix[n - 1][n - 2], -1000);
        for _ in 1..4 {
            Solution::rotate(&mut matrix);
        }
        assert_eq!(matrix, original);
    }
}
