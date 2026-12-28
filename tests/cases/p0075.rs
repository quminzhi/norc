struct Solution;

fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    Solution::sort_colors(&mut nums);
    assert_eq!(nums, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn examples() {
    check(vec![2, 0, 2, 1, 1, 0], vec![0, 0, 1, 1, 2, 2]);
    check(vec![2, 0, 1], vec![0, 1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn missing_colors() {
    check(vec![0], vec![0]);
    check(vec![1, 1, 1], vec![1, 1, 1]);
    check(vec![2, 2, 0, 2], vec![0, 2, 2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn already_sorted_and_reversed() {
    check(vec![0, 1, 1, 2], vec![0, 1, 1, 2]);
    check(vec![2, 2, 1, 0, 0], vec![0, 0, 1, 2, 2]);
    check(vec![2, 1, 2, 0, 1, 0, 0], vec![0, 0, 0, 1, 1, 2, 2]);
}
