struct Solution;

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
