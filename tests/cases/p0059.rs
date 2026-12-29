struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0059")]
fn small_squares() {
    assert_eq!(Solution::generate_matrix(1), vec![vec![1]]);
    assert_eq!(Solution::generate_matrix(2), vec![vec![1, 2], vec![4, 3]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0059")]
fn odd_sized_center() {
    assert_eq!(
        Solution::generate_matrix(3),
        vec![vec![1, 2, 3], vec![8, 9, 4], vec![7, 6, 5]]
    );
    assert_eq!(
        Solution::generate_matrix(5),
        vec![
            vec![1, 2, 3, 4, 5],
            vec![16, 17, 18, 19, 6],
            vec![15, 24, 25, 20, 7],
            vec![14, 23, 22, 21, 8],
            vec![13, 12, 11, 10, 9]
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0059")]
fn even_inner_ring() {
    assert_eq!(
        Solution::generate_matrix(4),
        vec![
            vec![1, 2, 3, 4],
            vec![12, 13, 14, 5],
            vec![11, 16, 15, 6],
            vec![10, 9, 8, 7]
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0059")]
fn outer_ring_follows_the_four_edges_in_order() {
    for n in 6..=20 {
        let matrix = Solution::generate_matrix(n as i32);
        assert_eq!(matrix.len(), n);
        assert!(matrix.iter().all(|row| row.len() == n));
        for (i, row) in matrix.iter().enumerate() {
            assert_eq!(matrix[0][i], (1 + i) as i32);
            assert_eq!(row[n - 1], (n + i) as i32);
            assert_eq!(matrix[n - 1][n - 1 - i], (2 * n - 1 + i) as i32);
            if i > 0 {
                assert_eq!(row[0], (4 * n - 3 - i) as i32);
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0059")]
fn inner_square_is_a_smaller_spiral_with_an_offset() {
    for n in 6..=20 {
        let m = Solution::generate_matrix(n);
        let inner = Solution::generate_matrix(n - 2);
        let offset = n * n - (n - 2) * (n - 2);
        for (r, row) in inner.iter().enumerate() {
            for (c, &x) in row.iter().enumerate() {
                assert_eq!(m[r + 1][c + 1], x + offset, "n={n} inner entry ({r}, {c})");
            }
        }
    }
}
