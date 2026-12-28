struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0397")]
fn base_and_powers() {
    assert_eq!(Solution::integer_replacement(1), 0);
    assert_eq!(Solution::integer_replacement(2), 1);
    assert_eq!(Solution::integer_replacement(8), 3);
    assert_eq!(Solution::integer_replacement(1024), 10);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0397")]
fn choose_the_odd_step() {
    assert_eq!(Solution::integer_replacement(3), 2);
    assert_eq!(Solution::integer_replacement(7), 4);
    assert_eq!(Solution::integer_replacement(15), 5);
    assert_eq!(Solution::integer_replacement(2147483647), 32);
}
