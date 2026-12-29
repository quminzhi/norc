struct Solution;

#[track_caller]
fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    let k = Solution::remove_duplicates(&mut nums);
    assert_eq!(k, expected.len() as i32);
    assert_eq!(&nums[..k as usize], expected.as_slice());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0080")]
fn examples() {
    check(vec![1, 1, 1, 2, 2, 3], vec![1, 1, 2, 2, 3]);
    check(vec![0, 0, 1, 1, 1, 1, 2, 3, 3], vec![0, 0, 1, 1, 2, 3, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0080")]
fn already_valid() {
    check(vec![1], vec![1]);
    check(vec![2, 2], vec![2, 2]);
    check(vec![-3, -1, 0, 2], vec![-3, -1, 0, 2]);
    check(vec![1, 1, 2, 2], vec![1, 1, 2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0080")]
fn long_runs_at_the_edges() {
    check(vec![-1, -1, -1, -1], vec![-1, -1]);
    check(vec![-3, -3, -3, -2, 0, 0, 0, 0], vec![-3, -3, -2, 0, 0]);
    check(vec![5, 6, 6, 6], vec![5, 6, 6]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0080")]
fn middle_run_changes_length_at_third_occurrence() {
    for count in 1..=8 {
        let input = [
            vec![-10_000, -10_000, -5],
            vec![0; count],
            vec![1, 1, 10_000],
        ]
        .concat();
        let expected = [
            vec![-10_000, -10_000, -5],
            vec![0; count.min(2)],
            vec![1, 1, 10_000],
        ]
        .concat();
        check(input, expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0080")]
fn several_runs_discard_different_numbers_of_entries() {
    for repeats in [3, 4, 7, 20] {
        let input = (-20..=20).flat_map(|x| vec![x; repeats]).collect();
        let expected = (-20..=20).flat_map(|x| [x, x]).collect();
        check(input, expected);
    }
}
