struct Solution;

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
