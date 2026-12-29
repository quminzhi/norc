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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0375")]
fn first_guesses_change_as_the_interval_grows() {
    for (n, price) in [
        (8, 12),
        (9, 14),
        (11, 18),
        (12, 21),
        (13, 24),
        (14, 27),
        (15, 30),
        (16, 34),
        (17, 38),
        (20, 49),
    ] {
        assert_eq!(Solution::get_money_amount(n), price, "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0375")]
fn intervals_around_powers_of_two() {
    for (n, price) in [
        (32, 86),
        (49, 166),
        (50, 172),
        (51, 178),
        (63, 226),
        (64, 230),
        (100, 400),
    ] {
        assert_eq!(Solution::get_money_amount(n), price, "n={n}");
    }
}
