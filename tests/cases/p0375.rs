struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0375")]
fn short_intervals() {
    assert_eq!(Solution::get_money_amount(1), 0);
    assert_eq!(Solution::get_money_amount(2), 1);
    assert_eq!(Solution::get_money_amount(3), 2);
    assert_eq!(Solution::get_money_amount(4), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0375")]
fn adversarial_secret() {
    assert_eq!(Solution::get_money_amount(5), 6);
    assert_eq!(Solution::get_money_amount(6), 8);
    assert_eq!(Solution::get_money_amount(7), 10);
    assert_eq!(Solution::get_money_amount(10), 16);
    assert_eq!(Solution::get_money_amount(200), 952);
}
