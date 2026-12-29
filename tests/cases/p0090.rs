struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::subsets_with_dup(nums);
    for subset in &mut actual {
        subset.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0090")]
fn repetitions_in_any_position() {
    check(
        vec![2, 1, 2],
        vec![
            vec![],
            vec![1],
            vec![2],
            vec![1, 2],
            vec![2, 2],
            vec![1, 2, 2],
        ],
    );
    check(
        vec![-1, 0, -1],
        vec![
            vec![],
            vec![-1],
            vec![0],
            vec![-1, 0],
            vec![-1, -1],
            vec![-1, -1, 0],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0090")]
fn one_distinct_value() {
    check(vec![0], vec![vec![], vec![0]]);
    check(vec![5; 3], vec![vec![], vec![5], vec![5, 5], vec![5, 5, 5]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0090")]
fn no_duplicates() {
    check(vec![2, -1], vec![vec![], vec![-1], vec![2], vec![-1, 2]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0090")]
fn maximum_multiplicity_includes_every_possible_count() {
    for n in 4..=10 {
        check(
            vec![-10; n],
            (0..=n).map(|copies| vec![-10; copies]).collect(),
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0090")]
fn distinct_results_match_deduplicated_index_masks() {
    for values in [
        vec![0, 10, 0, -10, 10],
        vec![1, 2, 3, 1, 2, 3],
        vec![2, 2, 3, 1, 2, 2, 1],
        vec![0, 1, 0, -1, 0, 1, 0, -1, 0, 1],
        vec![9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
    ] {
        let mut expected = Vec::new();
        for mask in 0..1 << values.len() {
            let mut subset: Vec<_> = (0..values.len())
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| values[i])
                .collect();
            subset.sort_unstable();
            expected.push(subset);
        }
        expected.sort_unstable();
        expected.dedup();
        check(values, expected);
    }
}
