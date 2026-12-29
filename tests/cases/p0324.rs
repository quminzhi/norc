struct Solution;

#[track_caller]
fn check(values: &[i32]) {
    let mut result = values.to_vec();
    Solution::wiggle_sort(&mut result);
    for (i, pair) in result.windows(2).enumerate() {
        assert!(
            if i % 2 == 0 {
                pair[0] < pair[1]
            } else {
                pair[0] > pair[1]
            },
            "invalid pair in {result:?}"
        );
    }
    let mut expected = values.to_vec();
    result.sort_unstable();
    expected.sort_unstable();
    assert_eq!(result, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0324")]
fn strict_alternation() {
    check(&[1, 5, 1, 1, 6, 4]);
    check(&[1, 3, 2, 2, 3, 1]);
    check(&[2, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0324")]
fn odd_size_or_repeated_peaks() {
    check(&[0]);
    check(&[4, 5, 5, 6]);
    check(&[1, 1, 1, 3, 2]);
    check(&[5, 4, 3, 2, 1]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0324")]
fn median_occurs_in_both_halves() {
    check(&[1, 2, 2, 2, 3, 3]);
    check(&[1, 1, 2, 2, 2, 3]);
    check(&[0, 0, 1, 1, 1, 2, 2]);
    check(&[5000, 0, 5000, 0, 5000, 0, 0]);
    check(&[9, 9, 9, 5, 5, 5]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0324")]
fn permutations_of_known_valid_wiggles() {
    for mut nums in [
        vec![0, 3, 1, 3, 0, 2, 1],
        vec![1, 3, 2, 3, 2, 4, 1, 2],
        vec![1, 2, 1, 2, 1, 2, 1, 2, 1],
    ] {
        for _ in 0..nums.len() {
            check(&nums);
            nums.rotate_left(1);
        }
        nums.sort_unstable();
        check(&nums);
        nums.reverse();
        check(&nums);
    }
}
