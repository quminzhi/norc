struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0319")]
fn initial_and_small_counts() {
    assert_eq!(Solution::bulb_switch(0), 0);
    assert_eq!(Solution::bulb_switch(1), 1);
    assert_eq!(Solution::bulb_switch(2), 1);
    assert_eq!(Solution::bulb_switch(3), 1);
    assert_eq!(Solution::bulb_switch(4), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0319")]
fn perfect_square_boundaries() {
    assert_eq!(Solution::bulb_switch(15), 3);
    assert_eq!(Solution::bulb_switch(16), 4);
    assert_eq!(Solution::bulb_switch(17), 4);
    assert_eq!(Solution::bulb_switch(1000000000), 31622);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0319")]
fn toggle_small_bulbs_round_by_round() {
    for n in 5..=128 {
        let mut bulbs = vec![false; n];
        for period in 1..=n {
            for i in (period - 1..n).step_by(period) {
                bulbs[i] = !bulbs[i];
            }
        }
        let expected = bulbs.into_iter().filter(|&on| on).count();
        assert_eq!(Solution::bulb_switch(n as i32), expected as i32, "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0319")]
fn just_below_large_squares_needs_full_precision() {
    for root in [101, 1024, 10000, 20001, 31622] {
        let square = root * root;
        assert_eq!(Solution::bulb_switch(square - 1), root - 1);
        assert_eq!(Solution::bulb_switch(square), root);
        assert_eq!(Solution::bulb_switch(square + 1), root);
    }
}
