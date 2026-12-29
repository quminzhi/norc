struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn examples() {
    assert!(Solution::search_matrix(
        vec![vec![1, 3, 5, 7], vec![10, 11, 16, 20], vec![23, 30, 34, 60]],
        3
    ));
    assert!(!Solution::search_matrix(
        vec![vec![1, 3, 5, 7], vec![10, 11, 16, 20], vec![23, 30, 34, 60]],
        13
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn boundaries_and_gaps() {
    assert!(Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], -3));
    assert!(Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 4));
    assert!(!Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 0));
    assert!(!Solution::search_matrix(vec![vec![-3, -2], vec![2, 4]], 5));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn thin_matrices() {
    assert!(!Solution::search_matrix(vec![vec![1]], 0));
    assert!(Solution::search_matrix(vec![vec![1]], 1));
    assert!(Solution::search_matrix(vec![vec![-1, -1, 2]], -1));
    assert!(Solution::search_matrix(vec![vec![-4], vec![2], vec![7]], 2));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn duplicate_runs_and_gaps_around_zero() {
    let matrix = vec![
        vec![-10, -10, -8, -7],
        vec![-4, -4, -4, -4],
        vec![0, 1, 1, 1],
        vec![4, 5, 5, 9],
    ];
    for x in -12..=11 {
        let expected = matrix.iter().any(|row| row.contains(&x));
        assert_eq!(
            Solution::search_matrix(matrix.clone(), x),
            expected,
            "target={x}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0074")]
fn changing_row_width_does_not_change_membership() {
    let values = [-10_000, -501, -500, -2, 0, 3, 7, 9, 10, 11, 101, 10_000];
    for width in [1, 2, 3, 4, 6, 12] {
        let matrix: Vec<_> = values.chunks(width).map(<[_]>::to_vec).collect();
        for target in [-10_000, -501, -499, 0, 1, 9, 11, 10_000] {
            assert_eq!(
                Solution::search_matrix(matrix.clone(), target),
                values.contains(&target),
                "width={width}, target={target}"
            );
        }
    }
}
