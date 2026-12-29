struct Solution;

#[track_caller]
fn check(nums: &[i32]) {
    let index = Solution::find_peak_element(nums.to_vec()) as usize;
    assert!(index < nums.len(), "invalid index {index} for {nums:?}");
    assert!(
        index == 0 || nums[index] > nums[index - 1],
        "left neighbor at {index} in {nums:?}"
    );
    assert!(
        index + 1 == nums.len() || nums[index] > nums[index + 1],
        "right neighbor at {index} in {nums:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0162")]
fn single_or_monotone() {
    check(&[i32::MIN]);
    check(&[1, 2]);
    check(&[2, 1]);
    check(&[-4, -3, -2, -1]);
    check(&[i32::MAX, 0, i32::MIN]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0162")]
fn one_interior_peak() {
    check(&[1, 2, 3, 1]);
    check(&[i32::MIN, -1, i32::MIN]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0162")]
fn accept_any_valid_peak() {
    check(&[1, 2, 1, 3, 5, 6, 4]);
    check(&[2, 1, 2]);
    check(&[3, 1, 2, 1, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0162")]
fn all_slope_patterns_accept_any_peak() {
    for mask in 0..256 {
        let mut values = vec![0];
        for i in 0..8 {
            let step = if mask & (1 << i) == 0 { -1 } else { 1 };
            values.push(values[i] + step);
        }
        check(&values);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0162")]
fn adversarial_locations_in_long_arrays() {
    for peak in [0_i32, 1, 499, 500, 998, 999] {
        let nums: Vec<_> = (0..1000).map(|i| -(i - peak).abs()).collect();
        check(&nums);
    }
    check(&[i32::MIN, i32::MAX, i32::MIN, i32::MAX, i32::MIN]);
}
