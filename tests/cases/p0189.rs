struct Solution;

fn check(values: &[i32], k: i32, expected: &[i32]) {
    let mut nums = values.to_vec();
    Solution::rotate(&mut nums, k);
    assert_eq!(nums, expected, "rotate {values:?} by {k}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0189")]
fn direction_and_values() {
    check(&[1, 2, 3, 4, 5, 6, 7], 3, &[5, 6, 7, 1, 2, 3, 4]);
    check(&[-1, -100, 3, 99], 2, &[3, 99, -1, -100]);
    check(&[1, 1, 2, 2, 3], 1, &[3, 1, 1, 2, 2]);
    check(&[i32::MIN, i32::MAX], 1, &[i32::MAX, i32::MIN]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0189")]
fn zero_full_and_extra_turns() {
    check(&[2, 4, 6], 0, &[2, 4, 6]);
    check(&[1, 2, 3], 6, &[1, 2, 3]);
    check(&[7], 100_000, &[7]);
    check(&[2, 4, 6], 100_000, &[6, 2, 4]);
}
