struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::three_sum(nums);
    for group in &mut actual {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0015")]
fn unique_results() {
    check(
        vec![-1, 0, 1, 2, -1, -4],
        vec![vec![-1, -1, 2], vec![-1, 0, 1]],
    );
    check(vec![-2, 0, 0, 2, 2], vec![vec![-2, 0, 2]]);
    check(vec![0, 0, 0, 0], vec![vec![0, 0, 0]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0015")]
fn missing_or_single_match() {
    check(vec![0, 1, 1], vec![]);
    check(vec![-3, -2, -1], vec![]);
    check(vec![1, 1, -2], vec![vec![-2, 1, 1]]);
    check(vec![100_000, -100_000, 0], vec![vec![-100_000, 0, 100_000]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0015")]
fn duplicates_must_be_available_at_different_positions() {
    check(vec![-2, 1, 3], vec![]);
    check(vec![-2, 1, 1, 1, 1], vec![vec![-2, 1, 1]]);
    check(
        vec![-1, -1, 0, 0, 0, 1, 1],
        vec![vec![-1, 0, 1], vec![0, 0, 0]],
    );
    check(
        vec![-100_000, 50_000, 50_000, 100_000, 0],
        vec![vec![-100_000, 0, 100_000], vec![-100_000, 50_000, 50_000]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0015")]
fn compare_with_index_triples_on_duplicate_heavy_inputs() {
    for extra in -4..=4 {
        let values = [3, -2, 0, 2, -1, extra, -2, 1, 0];
        let mut expected = std::collections::BTreeSet::new();
        for (i, &a) in values.iter().enumerate() {
            for j in i + 1..values.len() {
                for &c in &values[j + 1..] {
                    if a + values[j] + c == 0 {
                        let mut triple = vec![a, values[j], c];
                        triple.sort_unstable();
                        expected.insert(triple);
                    }
                }
            }
        }
        check(values.to_vec(), expected.into_iter().collect());
    }
}
