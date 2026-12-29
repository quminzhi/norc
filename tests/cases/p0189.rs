struct Solution;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0189")]
fn small_rotations_match_a_direct_index_permutation() {
    for n in 2..=18 {
        let v: Vec<_> = (0..n as i32).map(|i| 3 * i - 7).collect();
        for k in 0..=2 * n + 1 {
            let mut expected = vec![0; n];
            for (i, &value) in v.iter().enumerate() {
                expected[(i + k) % n] = value;
            }
            check(&v, k as i32, &expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0189")]
fn extreme_length_and_nontrivial_divisor() {
    let mut nums: Vec<_> = (0..100_000).collect();
    Solution::rotate(&mut nums, 75_000);
    let expected: Vec<_> = (25_000..100_000).chain(0..25_000).collect();
    assert_eq!(nums, expected);
    Solution::rotate(&mut nums, 25_000);
    assert_eq!(nums, (0..100_000).collect::<Vec<_>>());
}
