struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0152")]
fn mixed_signs() {
    assert_eq!(Solution::max_product(vec![2, 3, -2, 4]), 6);
    assert_eq!(Solution::max_product(vec![-2, 3, -4]), 24);
    assert_eq!(Solution::max_product(vec![-2, -3, -4]), 12);
    assert_eq!(Solution::max_product(vec![-1, -2, -9, -6]), 108);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0152")]
fn zero_separates_runs() {
    assert_eq!(Solution::max_product(vec![-2, 0, -1]), 0);
    assert_eq!(Solution::max_product(vec![0, -2, -3, 0, 2]), 6);
    assert_eq!(Solution::max_product(vec![0, 2, 0, 3, 0]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0152")]
fn nonempty_is_required() {
    assert_eq!(Solution::max_product(vec![-9]), -9);
    assert_eq!(Solution::max_product(vec![0]), 0);
    assert_eq!(Solution::max_product(vec![7]), 7);
    assert_eq!(
        Solution::max_product(vec![10, 10, 10, 10, 10, 10, 10, 10, 10]),
        1000000000
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0152")]
fn all_short_products_against_enumeration() {
    for code in 0..5_i32.pow(5) {
        let nums: Vec<_> = (0..5).map(|i| code / 5_i32.pow(i) % 5 - 2).collect();
        let mut best = i32::MIN;
        for start in 0..nums.len() {
            let mut product = 1;
            for value in &nums[start..] {
                product *= value;
                best = best.max(product);
            }
        }
        assert_eq!(Solution::max_product(nums.clone()), best, "{nums:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0152")]
fn optimal_run_near_the_end() {
    let mut values = vec![0; 20_000];
    values[19_995..].copy_from_slice(&[-10, 9, -10, 8, -1]);
    assert_eq!(Solution::max_product(values), 7200);
    assert_eq!(Solution::max_product(vec![-1; 19_999]), 1);
}
