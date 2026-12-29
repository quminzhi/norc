struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0167")]
fn one_based_indices() {
    assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![1, 2]);
    assert_eq!(Solution::two_sum(vec![2, 3, 4], 6), vec![1, 3]);
    assert_eq!(Solution::two_sum(vec![1, 2, 4, 9, 13], 22), vec![4, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0167")]
fn different_positions_may_have_equal_values() {
    assert_eq!(Solution::two_sum(vec![3, 3], 6), vec![1, 2]);
    assert_eq!(Solution::two_sum(vec![-3, 0, 0, 5], 0), vec![2, 3]);
    assert_eq!(Solution::two_sum(vec![1, 2, 3, 4, 4], 8), vec![4, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0167")]
fn signed_values() {
    assert_eq!(Solution::two_sum(vec![-1, 0], -1), vec![1, 2]);
    assert_eq!(Solution::two_sum(vec![-1000, -4, 1, 1000], 0), vec![1, 4]);
    assert_eq!(Solution::two_sum(vec![-9, -7, -4, -1], -8), vec![2, 4]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0167")]
fn every_pair_in_a_sequence_with_unique_pair_sums() {
    // Two different powers of two identify their pair unambiguously.
    let nums: Vec<_> = (0..10).map(|i| (1 << i) - 100).collect();
    for i in 0..nums.len() {
        for j in i + 1..nums.len() {
            let target = nums[i] + nums[j];
            assert_eq!(
                Solution::two_sum(nums.clone(), target),
                [i as i32 + 1, j as i32 + 1],
                "target {target}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0167")]
fn duplicate_runs_around_the_unique_solution() {
    let mut nums = vec![0; 30_000];
    nums[0] = -1000;
    nums[1] = -999;
    nums[29_999] = 1000;
    assert_eq!(Solution::two_sum(nums, 1), [2, 30_000]);
    assert_eq!(
        Solution::two_sum(vec![-1000, -1000, -500, -500, -1], -1000),
        [3, 4]
    );
    assert_eq!(
        Solution::two_sum(vec![-1, 500, 500, 999, 999], 1000),
        [2, 3]
    );
}
