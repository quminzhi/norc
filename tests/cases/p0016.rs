struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0016")]
fn closest_and_exact() {
    assert_eq!(Solution::three_sum_closest(vec![-1, 2, 1, -4], 1), 2);
    assert_eq!(Solution::three_sum_closest(vec![0, 0, 0], 1), 0);
    assert_eq!(Solution::three_sum_closest(vec![2, -1, 3, 7], 4), 4);
    assert_eq!(Solution::three_sum_closest(vec![1, 1, 1, 0], -100), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0016")]
fn targets_outside_range() {
    assert_eq!(Solution::three_sum_closest(vec![-10, -8, -1, -2], 0), -11);
    assert_eq!(Solution::three_sum_closest(vec![5, 1, 4, 0], 100), 10);
    assert_eq!(Solution::three_sum_closest(vec![-1000, 0, 1000], 10_000), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0016")]
fn extreme_targets_and_repeated_values() {
    for (nums, target, expected) in [
        (vec![1000; 500], 10_000, 3000),
        (vec![-1000; 500], -10_000, -3000),
        (vec![4, 4, 4, 4, -3], 3, 5),
        (vec![-8, -7, 11, 11], -6, -4),
        (vec![3, 3, 7, -1], 9, 9),
        (vec![-1000, -1000, 1000, 1000], 999, 1000),
    ] {
        assert_eq!(Solution::three_sum_closest(nums, target), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0016")]
fn all_targets_with_a_unique_closest_sum() {
    let values = [-9, -3, -3, 1, 6, 8, 15];
    let mut sums = std::collections::BTreeSet::new();
    for (i, &a) in values.iter().enumerate() {
        for j in i + 1..values.len() {
            for &c in &values[j + 1..] {
                sums.insert(a + values[j] + c);
            }
        }
    }
    for target in -25_i32..=35 {
        let gap = sums.iter().map(|&s| (s - target).abs()).min().unwrap();
        let best: Vec<_> = sums
            .iter()
            .copied()
            .filter(|s| (s - target).abs() == gap)
            .collect();
        if let [expected] = best[..] {
            assert_eq!(
                Solution::three_sum_closest(values.to_vec(), target),
                expected,
                "target {target}"
            );
        }
    }
}
