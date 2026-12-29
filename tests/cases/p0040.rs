struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, target: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combination_sum2(nums, target);
    for group in &mut actual {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0040")]
fn duplicate_values_distinct_occurrences() {
    check(
        vec![10, 1, 2, 7, 6, 1, 5],
        8,
        vec![vec![1, 1, 6], vec![1, 2, 5], vec![1, 7], vec![2, 6]],
    );
    check(vec![2, 5, 2, 1, 2], 5, vec![vec![1, 2, 2], vec![5]]);
    check(vec![1, 1, 1, 1, 1], 3, vec![vec![1, 1, 1]]);
    check(
        vec![3, 1, 2, 2, 4],
        4,
        vec![vec![1, 3], vec![2, 2], vec![4]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0040")]
fn cannot_reuse_a_position() {
    check(vec![2], 4, vec![]);
    check(vec![1, 2, 5], 4, vec![]);
    check(vec![3, 3], 6, vec![vec![3, 3]]);
    check(vec![30], 30, vec![vec![30]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0040")]
fn maximum_input_and_rare_values() {
    check(vec![1; 100], 30, vec![vec![1; 30]]);
    check(vec![50; 100], 30, vec![]);
    check(vec![30, 30, 30, 30], 30, vec![vec![30]]);
    check(
        vec![1, 1, 1, 2, 2, 2],
        6,
        vec![vec![1, 1, 2, 2], vec![2, 2, 2]],
    );
    check(vec![4, 1, 1, 4, 1], 7, vec![vec![1, 1, 1, 4]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0040")]
fn all_subsets_of_a_multiset() {
    let values = [5, 1, 2, 2, 6, 1, 3, 7];
    for target in 1..=30 {
        let mut expected = std::collections::BTreeSet::new();
        for mask in 1..1 << values.len() {
            let mut chosen: Vec<i32> = values
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, x)| *x)
                .collect();
            if chosen.iter().sum::<i32>() == target {
                chosen.sort_unstable();
                expected.insert(chosen);
            }
        }
        check(values.to_vec(), target, expected.into_iter().collect());
    }
}
