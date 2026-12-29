struct Solution;

#[track_caller]
fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    let k = Solution::remove_duplicates(&mut nums);
    assert_eq!(k as usize, expected.len());
    assert_eq!(&nums[..expected.len()], expected.as_slice());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0026")]
fn runs_at_start_middle_and_end() {
    check(vec![1, 1, 2], vec![1, 2]);
    check(vec![0, 0, 1, 1, 1, 2, 2, 3, 3, 4], vec![0, 1, 2, 3, 4]);
    check(vec![-3, -1, -1, 0, 0], vec![-3, -1, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0026")]
fn all_equal_or_unique() {
    check(vec![4], vec![4]);
    check(vec![2, 2, 2], vec![2]);
    check(vec![-100, 0, 100], vec![-100, 0, 100]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0026")]
fn uneven_runs_at_the_numeric_limits() {
    check(vec![-100, -100, -100, -99, 100, 100], vec![-100, -99, 100]);
    check(vec![-2, -2, -2, -1, 0, 0, 0, 1, 1], vec![-2, -1, 0, 1]);
    check(vec![0, 0, 1], vec![0, 1]);
    check(vec![7, 8, 8, 8, 8], vec![7, 8]);
    check(vec![-5, -5], vec![-5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0026")]
fn long_runs_and_every_distinct_value() {
    check(vec![100; 30_000], vec![100]);
    let values: Vec<_> = (-100..=100).collect();
    let repeated: Vec<_> = values.iter().flat_map(|&v| [v; 149]).collect();
    check(repeated, values);
}
