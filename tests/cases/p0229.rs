struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, mut expected: Vec<i32>) {
    let mut actual = Solution::majority_element(nums);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0229")]
fn one_or_two_answers() {
    check(vec![3, 2, 3], vec![3]);
    check(vec![1], vec![1]);
    check(vec![1, 2], vec![1, 2]);
    check(vec![1, 1, 1, 3, 3, 2, 2, 2], vec![1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0229")]
fn strict_threshold() {
    check(vec![1, 2, 3], vec![]);
    check(vec![0, 0, 1, 1, -1, -1], vec![]);
    check(vec![0, 0, 0, -1, -1], vec![-1, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0229")]
fn candidate_replacement_and_strictly_more_than_a_third() {
    check(vec![8, 8], vec![8]);
    check(vec![4, 5, 6, 7, 8, 7, 7], vec![7]);
    check(vec![-1, 1, 2, 3, 4, 5, 6], vec![]);
    check(vec![3, 4, 2, 3, 4, 1, 3, 4, 1], vec![]);
    check(vec![0, -1, 2, 0, -1, 2, 0, -1], vec![-1, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0229")]
fn all_short_arrays_agree_with_counts() {
    for mut code in 0..4096 {
        let nums: Vec<_> = (0..6)
            .map(|_| {
                let x = code % 4 - 2;
                code /= 4;
                x
            })
            .collect();
        let want = (-2..=1)
            .filter(|n| nums.iter().filter(|x| *x == n).count() > 2)
            .collect();
        check(nums, want);
    }
}
