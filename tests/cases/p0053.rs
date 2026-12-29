struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0053")]
fn best_range_can_be_internal() {
    assert_eq!(
        Solution::max_sub_array(vec![-2, 1, -3, 4, -1, 2, 1, -5, 4]),
        6
    );
    assert_eq!(Solution::max_sub_array(vec![1, -3, 5, -2, 6, -9]), 9);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0053")]
fn must_take_at_least_one() {
    assert_eq!(Solution::max_sub_array(vec![-5]), -5);
    assert_eq!(Solution::max_sub_array(vec![-9, -1, -5]), -1);
    assert_eq!(Solution::max_sub_array(vec![-1, 0, -2]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0053")]
fn endpoint_ranges() {
    assert_eq!(Solution::max_sub_array(vec![5, 4, -1, 7, 8]), 23);
    assert_eq!(Solution::max_sub_array(vec![4, -5, 2]), 4);
    assert_eq!(Solution::max_sub_array(vec![-9, 1, 2, 3]), 6);
    assert_eq!(Solution::max_sub_array(vec![0, 0]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0053")]
fn every_nonempty_subarray_on_short_ternary_inputs() {
    for mut code in 0..3_usize.pow(7) {
        let values: Vec<_> = (0..7)
            .map(|_| {
                let x = [-3, 0, 2][code % 3];
                code /= 3;
                x
            })
            .collect();
        let best = (1..=7)
            .flat_map(|len| values.windows(len))
            .map(|window| window.iter().sum::<i32>())
            .max()
            .unwrap();
        assert_eq!(Solution::max_sub_array(values.clone()), best, "{values:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0053")]
fn long_inputs_and_recovering_after_losses() {
    assert_eq!(
        Solution::max_sub_array(vec![10_000; 100_000]),
        1_000_000_000
    );
    assert_eq!(Solution::max_sub_array(vec![-10_000; 100_000]), -10_000);
    assert_eq!(Solution::max_sub_array(vec![0, -5, 0, -1, 0]), 0);
    assert_eq!(Solution::max_sub_array(vec![3, -2, 3, -2, 3]), 5);
    assert_eq!(Solution::max_sub_array(vec![6, -6, 9, -1, 1]), 9);
}
