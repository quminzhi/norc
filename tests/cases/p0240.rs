struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0240")]
fn overlapping_rows() {
    assert!(Solution::search_matrix(
        vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30]
        ],
        5
    ));
    assert!(!Solution::search_matrix(
        vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30]
        ],
        20
    ));
    assert!(Solution::search_matrix(
        vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30]
        ],
        18
    ));
    assert!(Solution::search_matrix(
        vec![
            vec![1, 4, 7, 11, 15],
            vec![2, 5, 8, 12, 19],
            vec![3, 6, 9, 16, 22],
            vec![10, 13, 14, 17, 24],
            vec![18, 21, 23, 26, 30]
        ],
        15
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0240")]
fn degenerate_shapes() {
    assert!(Solution::search_matrix(vec![vec![-1]], -1));
    assert!(!Solution::search_matrix(vec![vec![1, 2, 3]], 4));
    assert!(Solution::search_matrix(vec![vec![-3], vec![0], vec![8]], 0));
    assert!(!Solution::search_matrix(vec![vec![1]], 0));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0240")]
fn all_targets_between_interleaving_row_ranges() {
    for (height, width) in [(2, 9), (9, 2), (4, 7), (7, 4)] {
        let matrix: Vec<Vec<_>> = (0..height)
            .map(|row| (0..width).map(|col| 11 * row + 7 * col - 50).collect())
            .collect();
        for target in -55..=50 {
            let want = matrix.iter().any(|row| row.contains(&target));
            assert_eq!(
                Solution::search_matrix(matrix.clone(), target),
                want,
                "{height}x{width}, {target}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0240")]
fn both_orientations_of_a_thin_matrix() {
    let values = [-1_000_000_000, -3, 0, 9, 1_000_000_000];
    for target in [-1_000_000_000, -4, -3, 0, 2, 9, 1_000_000_000] {
        let want = values.contains(&target);
        assert_eq!(Solution::search_matrix(vec![values.to_vec()], target), want);
        assert_eq!(
            Solution::search_matrix(values.map(|x| vec![x]).to_vec(), target),
            want
        );
    }
}
