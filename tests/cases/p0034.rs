struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0034")]
fn runs_at_each_position() {
    assert_eq!(
        Solution::search_range(vec![5, 7, 7, 8, 8, 10], 8),
        vec![3, 4]
    );
    assert_eq!(Solution::search_range(vec![1, 1, 2], 1), vec![0, 1]);
    assert_eq!(Solution::search_range(vec![1, 2, 2], 2), vec![1, 2]);
    assert_eq!(Solution::search_range(vec![9, 9, 9, 9], 9), vec![0, 3]);
    assert_eq!(Solution::search_range(vec![0], 0), vec![0, 0]);
    assert_eq!(Solution::search_range(vec![-4, 0, 7], 0), vec![1, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0034")]
fn missing_or_empty() {
    assert_eq!(Solution::search_range(vec![], 0), vec![-1, -1]);
    assert_eq!(
        Solution::search_range(vec![5, 7, 7, 8, 8, 10], 6),
        vec![-1, -1]
    );
    assert_eq!(Solution::search_range(vec![1], 2), vec![-1, -1]);
    assert_eq!(Solution::search_range(vec![2, 3], 0), vec![-1, -1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0034")]
fn every_run_position_in_a_short_sorted_array() {
    for start in 0..=8 {
        for end in start..=8 {
            let mut values = vec![7; 8];
            values[..start].fill(-1);
            values[start..end].fill(0);
            let expected = if start == end {
                [-1, -1]
            } else {
                [start as i32, end as i32 - 1]
            };
            assert_eq!(Solution::search_range(values, 0), expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0034")]
fn one_long_run_with_singleton_neighbors() {
    let mut values = vec![0; 100_000];
    values[0] = -1_000_000_000;
    values[99_999] = 1_000_000_000;
    assert_eq!(Solution::search_range(values.clone(), 0), [1, 99_998]);
    assert_eq!(
        Solution::search_range(values.clone(), -1_000_000_000),
        [0, 0]
    );
    assert_eq!(
        Solution::search_range(values.clone(), 1_000_000_000),
        [99_999, 99_999]
    );
    assert_eq!(Solution::search_range(values, -1), [-1, -1]);
}
