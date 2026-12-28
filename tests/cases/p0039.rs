struct Solution;

fn check(nums: Vec<i32>, target: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combination_sum(nums, target);
    for group in &mut actual {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0039")]
fn unlimited_reuse() {
    check(vec![2, 3, 6, 7], 7, vec![vec![2, 2, 3], vec![7]]);
    check(
        vec![2, 3, 5],
        8,
        vec![vec![2, 2, 2, 2], vec![2, 3, 3], vec![3, 5]],
    );
    check(vec![3], 9, vec![vec![3, 3, 3]]);
    check(vec![7, 3, 2], 6, vec![vec![2, 2, 2], vec![3, 3]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0039")]
fn no_match_or_exact_match() {
    check(vec![2], 1, vec![]);
    check(vec![4, 6], 7, vec![]);
    check(vec![40], 40, vec![vec![40]]);
}
