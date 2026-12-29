struct Solution;

#[track_caller]
fn check(a: Vec<i32>, k: i32, mut expected: Vec<i32>) {
    let mut actual = Solution::top_k_frequent(a, k);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0347")]
fn frequency_not_magnitude() {
    check(vec![1, 1, 1, 2, 2, 3], 2, vec![1, 2]);
    check(vec![-3, -3, -3, 10, 2], 1, vec![-3]);
    check(vec![0, 5, 0, 5, 1], 2, vec![0, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0347")]
fn all_or_one_key() {
    check(vec![7], 1, vec![7]);
    check(vec![2, 1, 3], 3, vec![1, 2, 3]);
    check(vec![4, 4, 4, 4], 1, vec![4]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0347")]
fn ties_on_either_side_of_the_cutoff() {
    check(vec![7, -2, 3, 7, 0, -2], 2, vec![-2, 7]);
    check(vec![2, 2, 2, 1, 1, 3, 3, 0], 3, vec![2, 1, 3]);
    check(vec![0, -10_000, 10_000, 0, -10_000, 0], 1, vec![0]);
    check(
        vec![5, -5, 0, 1, -1, 5, 0, -1, -5, 1],
        5,
        vec![0, 1, -1, 5, -5],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0347")]
fn counts_above_sixteen_bits_and_a_close_second() {
    let mut nums = vec![42; 65_536];
    nums.extend(vec![-5; 34_463]);
    nums.push(0);
    check(nums.clone(), 1, vec![42]);
    check(nums, 2, vec![42, -5]);
}
