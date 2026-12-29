struct Solution;

#[track_caller]
fn check(values: &[i32]) {
    let mut nums = values.to_vec();
    Solution::wiggle_sort(&mut nums);
    for (i, pair) in nums.windows(2).enumerate() {
        if i % 2 == 0 {
            assert!(pair[0] <= pair[1], "{values:?} -> {nums:?}, index {i}")
        } else {
            assert!(pair[0] >= pair[1], "{values:?} -> {nums:?}, index {i}")
        }
    }
    let mut expected = values.to_vec();
    expected.sort_unstable();
    nums.sort_unstable();
    assert_eq!(nums, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0280")]
fn ordered_and_unordered() {
    check(&[3, 5, 2, 1, 6, 4]);
    check(&[1, 2, 3, 4, 5]);
    check(&[5, 4, 3, 2, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0280")]
fn duplicates_and_short_arrays() {
    check(&[1]);
    check(&[9, 1]);
    check(&[1, 1, 1, 1]);
    check(&[4, 3, 4, 3, 4, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0280")]
fn repeated_peaks_and_valleys() {
    check(&[0, 10000, 0, 10000, 0]);
    check(&[0, 0, 0, 1, 1, 1, 1]);
    check(&[6, 6, 6, 6, 1, 1]);
    check(&[1, 3, 2, 2, 3, 1]);
    check(&[10000, 0, 1, 1, 0, 10000]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0280")]
fn all_six_element_ternary_inputs() {
    for mut code in 0..3_i32.pow(6) {
        let mut input = [0; 6];
        for value in &mut input {
            *value = code % 3;
            code /= 3;
        }
        check(&input);
    }
}
