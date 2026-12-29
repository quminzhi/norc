struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0396")]
fn unrotated_or_wrapped() {
    assert_eq!(Solution::max_rotate_function(vec![4, 3, 2, 6]), 26);
    assert_eq!(Solution::max_rotate_function(vec![1, 2, 3]), 8);
    assert_eq!(Solution::max_rotate_function(vec![3, 1, 2]), 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0396")]
fn negatives_and_repetition() {
    assert_eq!(Solution::max_rotate_function(vec![100]), 0);
    assert_eq!(Solution::max_rotate_function(vec![-3, -1, -2]), -5);
    assert_eq!(Solution::max_rotate_function(vec![1, 1, 1]), 3);
    assert_eq!(Solution::max_rotate_function(vec![0, -1]), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0396")]
fn every_rotation_checked_by_direct_products() {
    for mut code in 0..5_i32.pow(5) {
        let mut nums: Vec<_> = (0..5)
            .map(|_| {
                let x = code % 5 - 2;
                code /= 5;
                x
            })
            .collect();
        let mut best = i32::MIN;
        for _ in 0..nums.len() {
            let score = nums.iter().enumerate().map(|(i, &x)| i as i32 * x).sum();
            best = best.max(score);
            nums.rotate_left(1);
        }
        assert_eq!(
            Solution::max_rotate_function(nums.clone()),
            best,
            "{nums:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0396")]
fn some_rotations_underflow_i32_but_the_maximum_fits() {
    // The maximum places all -2 values at the lowest indices.
    for count in [20_000, 30_000, 40_000] {
        let mut nums = vec![0; 100_000];
        nums[100_000 - count..].fill(-2);
        let n = count as i32;
        assert_eq!(Solution::max_rotate_function(nums), -n * (n - 1));
    }
}
