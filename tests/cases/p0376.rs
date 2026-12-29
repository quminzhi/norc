struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0376")]
fn changes_of_direction() {
    assert_eq!(Solution::wiggle_max_length(vec![1, 7, 4, 9, 2, 5]), 6);
    assert_eq!(
        Solution::wiggle_max_length(vec![1, 17, 5, 10, 13, 15, 10, 5, 16, 8]),
        7
    );
    assert_eq!(Solution::wiggle_max_length(vec![3, 1, 2]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0376")]
fn flat_and_monotone() {
    assert_eq!(Solution::wiggle_max_length(vec![4]), 1);
    assert_eq!(Solution::wiggle_max_length(vec![2, 2, 2]), 1);
    assert_eq!(Solution::wiggle_max_length(vec![1, 2, 3, 4]), 2);
    assert_eq!(Solution::wiggle_max_length(vec![5, 4, 4, 1]), 2);
    assert_eq!(Solution::wiggle_max_length(vec![4, 4, 6, 6, 5, 5, 8]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0376")]
fn equal_runs_at_peaks_and_valleys() {
    for (a, length) in [
        (vec![9, 9, 8, 8, 7, 7, 8, 8, 9], 3),
        (vec![1, 3, 3, 1, 1, 3, 3, 1], 5),
        (vec![0, 0, 0, 1, 0, 0], 3),
        ((0..1000).map(|i| i % 2).collect(), 1000),
    ] {
        assert_eq!(Solution::wiggle_max_length(a), length);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0376")]
fn compare_all_short_ternary_inputs_to_subsequences() {
    for mut code in 0..3_i32.pow(5) {
        let nums: Vec<_> = (0..5)
            .map(|_| {
                let x = code % 3;
                code /= 3;
                x
            })
            .collect();
        let mut best = 1;
        for mask in 1..32 {
            let seq: Vec<_> = (0..5)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| nums[i])
                .collect();
            let steps: Vec<_> = seq.windows(2).map(|p| (p[1] - p[0]).signum()).collect();
            if !steps.contains(&0) && steps.windows(2).all(|p| p[0] != p[1]) {
                best = best.max(seq.len() as i32);
            }
        }
        assert_eq!(Solution::wiggle_max_length(nums.clone()), best, "{nums:?}");
    }
}
