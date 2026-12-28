struct Solution;

fn check(nums: Vec<i32>, target: i32, expected: Vec<i32>) {
    let mut indices = Solution::two_sum(nums, target);
    indices.sort_unstable();
    assert_eq!(indices, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn pair_in_any_position() {
    check(vec![2, 7, 11, 15], 9, vec![0, 1]);
    check(vec![3, 2, 4], 6, vec![1, 2]);
    check(vec![5, 2, -1, 8], 13, vec![0, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn equal_values_need_two_indices() {
    check(vec![3, 3], 6, vec![0, 1]);
    check(vec![0, 5, 0], 0, vec![0, 2]);
    check(vec![4, 1, 7], 8, vec![1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0001")]
fn negative_and_large_values() {
    check(vec![-4, -9, 10, 7], -2, vec![1, 3]);
    check(vec![-1_000_000_000, 4, 1_000_000_000], 0, vec![0, 2]);
}
