struct Solution;

#[track_caller]
fn check(mut nums: Vec<i32>, val: i32, mut expected: Vec<i32>) {
    let k = Solution::remove_element(&mut nums, val);
    assert_eq!(k as usize, expected.len());
    let actual = &mut nums[..expected.len()];
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected.as_slice());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0027")]
fn mixed_runs_preserve_multiplicities() {
    check(vec![3, 2, 2, 3], 3, vec![2, 2]);
    check(vec![0, 1, 2, 2, 3, 0, 4, 2], 2, vec![0, 0, 1, 3, 4]);
    check(vec![5, 4, 3], 4, vec![3, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0027")]
fn empty_all_or_no_removals() {
    check(vec![], 1, vec![]);
    check(vec![4], 4, vec![]);
    check(vec![0, 0, 0], 0, vec![]);
    check(vec![7, 6, 6], 9, vec![6, 6, 7]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0027")]
fn runs_touching_each_boundary() {
    check(vec![0, 1, 0, 2, 0, 3, 0], 0, vec![1, 2, 3]);
    check(vec![50, 50, 50, 0], 50, vec![0]);
    check(vec![0, 50, 50, 50], 50, vec![0]);
    check(vec![50; 100], 100, vec![50; 100]);
    check(vec![0; 100], 0, vec![]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0027")]
fn every_binary_pattern_preserves_the_survivor_count() {
    for mask in 0..256_u32 {
        let nums: Vec<_> = (0..8).map(|i| i32::from(mask & (1 << i) != 0)).collect();
        let ones = mask.count_ones() as usize;
        check(nums.clone(), 1, vec![0; 8 - ones]);
        check(nums, 0, vec![1; ones]);
    }
}
