struct Solution;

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
