struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn mixed_paths() {
    assert_eq!(
        Solution::minimum_total(vec![vec![2], vec![3, 4], vec![6, 5, 7], vec![4, 1, 8, 3]]),
        11
    );
    assert_eq!(
        Solution::minimum_total(vec![vec![1], vec![2, 3], vec![9, 9, 0]]),
        4
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn negative_entries() {
    assert_eq!(Solution::minimum_total(vec![vec![-10]]), -10);
    assert_eq!(
        Solution::minimum_total(vec![vec![-1], vec![2, 3], vec![1, -1, -3]]),
        -1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn edge_paths_and_ties() {
    assert_eq!(
        Solution::minimum_total(vec![vec![1], vec![2, 9], vec![3, 8, 9]]),
        6
    );
    assert_eq!(
        Solution::minimum_total(vec![vec![0], vec![0, 0], vec![0, 0, 0]]),
        0
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn all_paths_in_small_irregular_triangles() {
    for height in 2..=9 {
        let tri: Vec<Vec<i32>> = (0..height)
            .map(|r| {
                (0..=r)
                    .map(|c| ((13 * r + 7 * c * r + 5 * c) % 23) - 11)
                    .collect()
            })
            .collect();
        // One bit per step chooses whether to move diagonally right.
        let expected = (0..1 << (height - 1))
            .map(|path| {
                let mut column = 0;
                let mut total = tri[0][0];
                for (step, row) in tri[1..].iter().enumerate() {
                    column += (path >> step) & 1;
                    total += row[column];
                }
                total
            })
            .min()
            .unwrap();
        assert_eq!(Solution::minimum_total(tri), expected, "height={height}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0120")]
fn long_paths_to_either_edge_at_maximum_height() {
    for position in [0, 1, 2] {
        let triangle = (1..=200)
            .map(|n| {
                let mut row = vec![10_000; n];
                let j = match position {
                    0 => 0,
                    1 => n / 2,
                    _ => n - 1,
                };
                row[j] = -10_000;
                row
            })
            .collect();
        assert_eq!(Solution::minimum_total(triangle), -2_000_000);
    }
}
