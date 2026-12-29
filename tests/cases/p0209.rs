struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0209")]
fn window_boundaries() {
    assert_eq!(Solution::min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3]), 2);
    assert_eq!(Solution::min_sub_array_len(4, vec![1, 4, 4]), 1);
    assert_eq!(Solution::min_sub_array_len(8, vec![2, 2, 2, 2]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0209")]
fn absent_or_overshoot() {
    assert_eq!(Solution::min_sub_array_len(11, vec![1, 1, 1, 1, 1]), 0);
    assert_eq!(Solution::min_sub_array_len(3, vec![5]), 1);
    assert_eq!(Solution::min_sub_array_len(8, vec![2, 5, 4, 1, 2]), 2);
    assert_eq!(Solution::min_sub_array_len(100, vec![99]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0209")]
fn shortest_window_can_move_past_an_earlier_match() {
    for (nums, target, want) in [
        (vec![9, 1, 1, 1], 10, 2),
        (vec![1, 1, 3, 4, 9], 9, 1),
        (vec![5, 1, 1, 1, 5], 10, 5),
        (vec![2, 1, 1, 1, 6, 3, 1], 8, 2),
        (vec![1, 2, 3, 4, 5], 11, 3),
        (vec![8, 1, 1, 1, 1, 8], 12, 5),
    ] {
        assert_eq!(Solution::min_sub_array_len(target, nums), want);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0209")]
fn every_short_binary_choice_against_all_windows() {
    for mask in 0..64 {
        let nums: Vec<_> = (0..6)
            .map(|i| if mask & (1 << i) == 0 { 1 } else { 4 })
            .collect();
        for target in 1..=25 {
            let expected = (1..=nums.len())
                .find(|&n| nums.windows(n).any(|w| w.iter().sum::<i32>() >= target))
                .unwrap_or(0);
            assert_eq!(
                Solution::min_sub_array_len(target, nums.clone()),
                expected as i32,
                "{nums:?}, target {target}"
            );
        }
    }
}
