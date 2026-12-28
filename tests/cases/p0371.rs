struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0371")]
fn carry_chains() {
    assert_eq!(Solution::get_sum(1, 2), 3);
    assert_eq!(Solution::get_sum(7, 1), 8);
    assert_eq!(Solution::get_sum(511, 1), 512);
    assert_eq!(Solution::get_sum(1000, 1000), 2000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0371")]
fn mixed_signs_and_zero() {
    assert_eq!(Solution::get_sum(-3, -8), -11);
    assert_eq!(Solution::get_sum(-7, 7), 0);
    assert_eq!(Solution::get_sum(0, 0), 0);
    assert_eq!(Solution::get_sum(0, -64), -64);
    assert_eq!(Solution::get_sum(-1000, 999), -1);
}
