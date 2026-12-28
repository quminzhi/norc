struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0309")]
fn cooldown_matters() {
    assert_eq!(Solution::max_profit(vec![1, 2, 3, 0, 2]), 3);
    assert_eq!(Solution::max_profit(vec![1, 2, 1, 2]), 1);
    assert_eq!(Solution::max_profit(vec![1, 4, 0, 1, 5]), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0309")]
fn flat_and_short_series() {
    assert_eq!(Solution::max_profit(vec![1]), 0);
    assert_eq!(Solution::max_profit(vec![2, 1]), 0);
    assert_eq!(Solution::max_profit(vec![1, 2]), 1);
    assert_eq!(Solution::max_profit(vec![3, 3, 3]), 0);
    assert_eq!(Solution::max_profit(vec![9, 7, 4, 1]), 0);
}
