struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0259")]
fn strict_inequality() {
    assert_eq!(Solution::three_sum_smaller(vec![-2, 0, 1, 3], 2), 2);
    assert_eq!(Solution::three_sum_smaller(vec![1, 2, 3], 6), 0);
    assert_eq!(Solution::three_sum_smaller(vec![1, 2, 3], 7), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0259")]
fn duplicates_and_short_arrays() {
    assert_eq!(Solution::three_sum_smaller(vec![0, 0, 0, 0], 1), 4);
    assert_eq!(Solution::three_sum_smaller(vec![0, 0, 0, 0], 0), 0);
    assert_eq!(Solution::three_sum_smaller(vec![], 0), 0);
    assert_eq!(Solution::three_sum_smaller(vec![2, 4], 9), 0);
    assert_eq!(Solution::three_sum_smaller(vec![-3, -3, -1, 2], -3), 2);
    assert_eq!(Solution::three_sum_smaller(vec![0; 3500], 1), 7_139_709_500);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0259")]
fn all_triples_by_index_for_short_inputs() {
    for mut code in 0..243 {
        let nums: Vec<_> = (0..5)
            .map(|_| {
                let x = code % 3 - 1;
                code /= 3;
                x
            })
            .collect();
        for target in -3..=4 {
            let mut count = 0;
            for i in 0..nums.len() {
                for j in i + 1..nums.len() {
                    for k in j + 1..nums.len() {
                        if nums[i] + nums[j] + nums[k] < target {
                            count += 1;
                        }
                    }
                }
            }
            assert_eq!(
                Solution::three_sum_smaller(nums.clone(), target),
                count,
                "{nums:?}, target {target}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0259")]
fn duplicate_groups_at_the_smallest_and_largest_allowed_values() {
    let nums = vec![-100, 100, -100, 100, -100, 100];
    for (target, expected) in [(-100, 1), (-99, 10), (0, 10), (99, 10), (100, 10)] {
        assert_eq!(Solution::three_sum_smaller(nums.clone(), target), expected);
    }
}
