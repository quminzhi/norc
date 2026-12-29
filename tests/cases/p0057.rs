struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0057")]
fn cross_one_or_many() {
    assert_eq!(
        Solution::insert(vec![vec![1, 3], vec![6, 9]], vec![2, 5]),
        vec![vec![1, 5], vec![6, 9]]
    );
    assert_eq!(
        Solution::insert(
            vec![
                vec![1, 2],
                vec![3, 5],
                vec![6, 7],
                vec![8, 10],
                vec![12, 16]
            ],
            vec![4, 8]
        ),
        vec![vec![1, 2], vec![3, 10], vec![12, 16]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0057")]
fn no_overlaps() {
    assert_eq!(Solution::insert(vec![], vec![3, 3]), vec![vec![3, 3]]);
    assert_eq!(
        Solution::insert(vec![vec![3, 4]], vec![0, 1]),
        vec![vec![0, 1], vec![3, 4]]
    );
    assert_eq!(
        Solution::insert(vec![vec![0, 1]], vec![3, 4]),
        vec![vec![0, 1], vec![3, 4]]
    );
    assert_eq!(
        Solution::insert(vec![vec![1, 3], vec![8, 9]], vec![5, 6]),
        vec![vec![1, 3], vec![5, 6], vec![8, 9]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0057")]
fn containment_and_touching() {
    assert_eq!(
        Solution::insert(vec![vec![1, 10]], vec![2, 5]),
        vec![vec![1, 10]]
    );
    assert_eq!(
        Solution::insert(vec![vec![1, 2], vec![4, 5]], vec![2, 4]),
        vec![vec![1, 5]]
    );
    assert_eq!(
        Solution::insert(vec![vec![2, 3], vec![4, 5]], vec![0, 7]),
        vec![vec![0, 7]]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0057")]
fn all_insertions_into_a_separated_chain() {
    let intervals = vec![vec![1, 3], vec![5, 5], vec![7, 9]];
    for start in 0..=10 {
        for end in start..=10 {
            let output = Solution::insert(intervals.clone(), vec![start, end]);
            assert!(output
                .iter()
                .all(|v| v.len() == 2 && 0 <= v[0] && v[0] <= v[1] && v[1] <= 10));
            assert!(output.windows(2).all(|pair| pair[0][1] < pair[1][0]));
            for point in 0..=20 {
                let original = (2 * start..=2 * end).contains(&point)
                    || intervals
                        .iter()
                        .any(|v| (2 * v[0]..=2 * v[1]).contains(&point));
                let inserted = output
                    .iter()
                    .any(|v| (2 * v[0]..=2 * v[1]).contains(&point));
                assert_eq!(original, inserted, "[{start},{end}] at {point}/2");
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0057")]
fn endpoints_and_adjacent_point_intervals() {
    for new_interval in [vec![0, 0], vec![100_000, 100_000], vec![2, 6], vec![4, 4]] {
        let values = vec![vec![0, 0], vec![2, 6], vec![100_000, 100_000]];
        assert_eq!(Solution::insert(values.clone(), new_interval), values);
    }
    assert_eq!(
        Solution::insert(vec![vec![0, 0], vec![2, 2]], vec![1, 1]),
        vec![vec![0, 0], vec![1, 1], vec![2, 2]]
    );
}
