struct Solution;

#[track_caller]
fn check(input: &[i32], expected: &[i32]) {
    let mut nums = input.to_vec();
    Solution::move_zeroes(&mut nums);
    assert_eq!(nums, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0283")]
fn interleaved_and_repeated_values() {
    check(&[0, 1, 0, 3, 12], &[1, 3, 12, 0, 0]);
    check(&[2, 0, -1, 2, 0, 0, 1], &[2, -1, 2, 1, 0, 0, 0]);
    check(
        &[0, 0, 0, i32::MIN, i32::MAX],
        &[i32::MIN, i32::MAX, 0, 0, 0],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0283")]
fn already_partitioned() {
    check(&[0], &[0]);
    check(&[0, 0], &[0, 0]);
    check(&[1, 2, 3], &[1, 2, 3]);
    check(&[1, 2, 0], &[1, 2, 0]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0283")]
fn every_zero_mask_preserves_nonzero_order() {
    for mask in 0..256 {
        let input: Vec<_> = (0..8)
            .map(|i| if mask & (1 << i) == 0 { 0 } else { i - 9 })
            .collect();
        let mut expected: Vec<_> = input.iter().copied().filter(|&n| n != 0).collect();
        expected.resize(input.len(), 0);
        check(&input, &expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0283")]
fn long_zero_runs_and_repeated_application() {
    let mut nums = vec![0; 10_000];
    nums[1024] = -7;
    nums[9999] = 9;
    let original_buffer = nums.as_ptr();
    for _ in 0..2 {
        Solution::move_zeroes(&mut nums);
        assert_eq!(nums.as_ptr(), original_buffer, "must mutate in place");
        assert_eq!(nums.len(), 10_000);
        assert_eq!(nums[..2], [-7, 9]);
        assert!(nums[2..].iter().all(|&x| x == 0));
    }
}
