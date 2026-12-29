struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0215")]
fn include_duplicates() {
    assert_eq!(Solution::find_kth_largest(vec![3, 2, 1, 5, 6, 4], 2), 5);
    assert_eq!(
        Solution::find_kth_largest(vec![3, 2, 3, 1, 2, 4, 5, 5, 6], 4),
        4
    );
    assert_eq!(Solution::find_kth_largest(vec![1, 1, 1], 2), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0215")]
fn extreme_ranks() {
    assert_eq!(Solution::find_kth_largest(vec![-5, -1, -3], 3), -5);
    assert_eq!(Solution::find_kth_largest(vec![3, -4, 9, 0], 1), 9);
    assert_eq!(Solution::find_kth_largest(vec![7], 1), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0215")]
fn every_rank_in_a_mixed_multiset() {
    let nums = [0, -10000, 7, 10000, 7, -1, 0, -1, 7, 10000];
    for (index, want) in [10000, 10000, 7, 7, 7, 0, 0, -1, -1, -10000]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            Solution::find_kth_largest(nums.to_vec(), index as i32 + 1),
            want
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0215")]
fn monotone_input_in_both_directions() {
    let mut nums: Vec<i32> = (-128..=128).collect();
    for _ in 0..2 {
        for k in [1, 2, 129, 256, 257] {
            assert_eq!(Solution::find_kth_largest(nums.clone(), k), 129 - k);
        }
        nums.reverse();
    }
}
