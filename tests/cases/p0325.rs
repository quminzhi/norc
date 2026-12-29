struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0325")]
fn signed_sums() {
    assert_eq!(Solution::max_sub_array_len(vec![1, -1, 5, -2, 3], 3), 4);
    assert_eq!(Solution::max_sub_array_len(vec![-2, -1, 2, 1], 1), 2);
    assert_eq!(Solution::max_sub_array_len(vec![-1, -2, -3], -5), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0325")]
fn earliest_prefix_and_absence() {
    assert_eq!(Solution::max_sub_array_len(vec![1, -1, 1, -1], 0), 4);
    assert_eq!(Solution::max_sub_array_len(vec![0, 0, 0], 0), 3);
    assert_eq!(Solution::max_sub_array_len(vec![8], 4), 0);
    assert_eq!(Solution::max_sub_array_len(vec![7], 7), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0325")]
fn all_windows_in_small_signed_arrays() {
    for mut code in 0..3_i32.pow(5) {
        let mut nums = [0; 5];
        for x in &mut nums {
            *x = code % 3 - 1;
            code /= 3;
        }
        for k in -3..=3 {
            let expected = (1..=nums.len())
                .rev()
                .find(|&len| nums.windows(len).any(|w| w.iter().sum::<i32>() == k))
                .unwrap_or(0);
            assert_eq!(
                Solution::max_sub_array_len(nums.to_vec(), k),
                expected as i32,
                "{nums:?}, k={k}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0325")]
fn repeated_prefixes_and_large_negative_targets() {
    assert_eq!(
        Solution::max_sub_array_len(vec![9, 0, 0, -2, 2, 0, 5, 1], 5),
        6
    );
    assert_eq!(
        Solution::max_sub_array_len(vec![1, -1, 0, -1, 3, -3, -1], -2),
        7
    );
    assert_eq!(Solution::max_sub_array_len(vec![2, 0, 0, -2, 9, 0], 9), 6);
    // The total fits i32, but the difference between a prefix and the target may not.
    assert_eq!(
        Solution::max_sub_array_len(vec![10_000; 150_000], -1_000_000_000),
        0
    );
}
