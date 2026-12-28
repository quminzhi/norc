struct Solution;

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
