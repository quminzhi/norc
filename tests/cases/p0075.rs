struct Solution;

#[track_caller]
fn check(mut nums: Vec<i32>, expected: Vec<i32>) {
    Solution::sort_colors(&mut nums);
    assert_eq!(nums, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn examples() {
    check(vec![2, 0, 2, 1, 1, 0], vec![0, 0, 1, 1, 2, 2]);
    check(vec![2, 0, 1], vec![0, 1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn missing_colors() {
    check(vec![0], vec![0]);
    check(vec![1, 1, 1], vec![1, 1, 1]);
    check(vec![2, 2, 0, 2], vec![0, 2, 2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn already_sorted_and_reversed() {
    check(vec![0, 1, 1, 2], vec![0, 1, 1, 2]);
    check(vec![2, 2, 1, 0, 0], vec![0, 0, 1, 2, 2]);
    check(vec![2, 1, 2, 0, 1, 0, 0], vec![0, 0, 0, 1, 1, 2, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn every_short_color_pattern() {
    for len in 1..=6 {
        for mut pattern in 0..3_i32.pow(len) {
            let nums: Vec<_> = (0..len)
                .map(|_| {
                    let value = pattern % 3;
                    pattern /= 3;
                    value
                })
                .collect();
            let mut expected = nums.clone();
            expected.sort_unstable();
            check(nums, expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0075")]
fn boundary_swaps_in_long_runs() {
    for (a, b, c) in [(0, 1, 299), (1, 298, 1), (150, 0, 150), (299, 1, 0)] {
        let expected = [vec![0; a], vec![1; b], vec![2; c]].concat();
        let mut input = [vec![2; c], vec![1; b], vec![0; a]].concat();
        input.rotate_left(1);
        check(input, expected);
    }
}
