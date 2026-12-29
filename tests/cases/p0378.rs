struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0378")]
fn mixed_rows() {
    assert_eq!(
        Solution::kth_smallest(vec![vec![1, 5, 9], vec![10, 11, 13], vec![12, 13, 15]], 8),
        13
    );
    assert_eq!(Solution::kth_smallest(vec![vec![1, 3], vec![2, 4]], 2), 2);
    assert_eq!(
        Solution::kth_smallest(vec![vec![-9, -5], vec![-8, -2]], 3),
        -5
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0378")]
fn ties_and_endpoints() {
    assert_eq!(Solution::kth_smallest(vec![vec![-5]], 1), -5);
    assert_eq!(Solution::kth_smallest(vec![vec![0, 0], vec![0, 0]], 3), 0);
    assert_eq!(
        Solution::kth_smallest(vec![vec![-1000000000, 1], vec![2, 1000000000]], 1),
        -1000000000
    );
    assert_eq!(Solution::kth_smallest(vec![vec![1, 1], vec![1, 8]], 4), 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0378")]
fn ranks_cross_rows_of_repeated_values() {
    let matrix = vec![vec![-9, -9, -8], vec![-9, -7, -7], vec![-7, -7, 4]];
    for (i, value) in [-9, -9, -9, -8, -7, -7, -7, -7, 4].into_iter().enumerate() {
        assert_eq!(Solution::kth_smallest(matrix.clone(), i as i32 + 1), value);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0378")]
fn every_rank_agrees_with_a_flat_sort() {
    for n in 2..=7 {
        let matrix: Vec<Vec<_>> = (0..n)
            .map(|r| (0..n).map(|c| r * 4 + c * 3 - 20).collect())
            .collect();
        let mut flat: Vec<_> = matrix.iter().flatten().copied().collect();
        flat.sort_unstable();
        for (i, x) in flat.into_iter().enumerate() {
            assert_eq!(
                Solution::kth_smallest(matrix.clone(), i as i32 + 1),
                x,
                "n={n}, rank {}",
                i + 1
            );
        }
    }
}
