struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0377")]
fn order_and_reuse() {
    assert_eq!(Solution::combination_sum4(vec![1, 2, 3], 4), 7);
    assert_eq!(Solution::combination_sum4(vec![3, 1], 4), 3);
    assert_eq!(Solution::combination_sum4(vec![2, 4], 8), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0377")]
fn missing_and_large_targets() {
    assert_eq!(Solution::combination_sum4(vec![9], 3), 0);
    assert_eq!(Solution::combination_sum4(vec![2], 6), 1);
    assert_eq!(Solution::combination_sum4(vec![4, 6], 7), 0);
    assert_eq!(Solution::combination_sum4(vec![1, 2], 45), 1836311903);
    assert_eq!(Solution::combination_sum4(vec![2, 4], 999), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0377")]
fn sequence_order_and_unusable_large_choices() {
    for (choices, target, ways) in [
        (vec![5, 2, 3], 5, 3),
        (vec![5, 3, 2], 6, 2),
        (vec![500, 1000], 1000, 2),
        (vec![999, 998, 997], 1000, 0),
        (vec![6, 4, 8], 11, 0),
        (vec![1, 1000], 1000, 2),
    ] {
        assert_eq!(
            Solution::combination_sum4(choices.clone(), target),
            ways,
            "{choices:?}, target {target}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0377")]
fn enumerate_short_sequences_without_memoization() {
    fn enumerate(nums: &[i32], left: i32) -> i32 {
        if left == 0 {
            return 1;
        }
        nums.iter()
            .filter(|&&x| x <= left)
            .map(|x| enumerate(nums, left - x))
            .sum()
    }
    for nums in [vec![1, 2], vec![1, 4, 3], vec![7, 2, 5], vec![6, 4]] {
        for target in 1..=11 {
            assert_eq!(
                Solution::combination_sum4(nums.clone(), target),
                enumerate(&nums, target),
                "{nums:?}, target {target}"
            );
        }
    }
}
