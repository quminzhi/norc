struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, target: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::four_sum(nums, target);
    for group in &mut actual {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0018")]
fn distinct_value_groups() {
    check(
        vec![1, 0, -1, 0, -2, 2],
        0,
        vec![vec![-2, -1, 1, 2], vec![-2, 0, 0, 2], vec![-1, 0, 0, 1]],
    );
    check(vec![2, 2, 2, 2, 2], 8, vec![vec![2, 2, 2, 2]]);
    check(vec![0, 0, 0], 0, vec![]);
    check(vec![0, 1, 2, 3], 12, vec![]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0018")]
fn sums_beyond_i32() {
    check(
        vec![1_000_000_000, 1_000_000_000, 1_000_000_000, 1_000_000_000],
        -294_967_296,
        vec![],
    );
    check(
        vec![
            -1_000_000_000,
            -1_000_000_000,
            -1_000_000_000,
            -1_000_000_000,
        ],
        294_967_296,
        vec![],
    );
    check(
        vec![1_000_000_000, -1_000_000_000, -1_000_000_000, 1_000_000_000],
        0,
        vec![vec![
            -1_000_000_000,
            -1_000_000_000,
            1_000_000_000,
            1_000_000_000,
        ]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0018")]
fn exact_multiplicity_and_too_few_indices() {
    check(vec![0], 0, vec![]);
    check(vec![1, -1], 0, vec![]);
    check(vec![1, 1, 2, 2], 5, vec![]);
    check(vec![1, 1, 2, 2], 6, vec![vec![1, 1, 2, 2]]);
    check(vec![0; 200], 0, vec![vec![0; 4]]);
    check(vec![-3, -3, -3, 5, 5], -4, vec![vec![-3, -3, -3, 5]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0018")]
fn cancel_large_pairs_and_collect_all_solutions() {
    let big = 1_000_000_000;
    check(
        vec![big, -big, big, 0, 0, -big],
        0,
        vec![vec![-big, -big, big, big], vec![-big, 0, 0, big]],
    );
    check(
        vec![-big, 1, 0, big, 0, big, -big],
        1,
        vec![vec![-big, 0, 1, big]],
    );
    check(
        vec![-3, -2, -1, 0, 1, 2, 3],
        0,
        vec![
            vec![-3, -2, 2, 3],
            vec![-3, -1, 1, 3],
            vec![-3, 0, 1, 2],
            vec![-2, -1, 0, 3],
            vec![-2, -1, 1, 2],
        ],
    );
}
