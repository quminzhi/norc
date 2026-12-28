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
