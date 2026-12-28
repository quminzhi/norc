struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0400")]
fn digit_width_transitions() {
    assert_eq!(Solution::find_nth_digit(1), 1);
    assert_eq!(Solution::find_nth_digit(9), 9);
    assert_eq!(Solution::find_nth_digit(10), 1);
    assert_eq!(Solution::find_nth_digit(11), 0);
    assert_eq!(Solution::find_nth_digit(189), 9);
    assert_eq!(Solution::find_nth_digit(190), 1);
    assert_eq!(Solution::find_nth_digit(192), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0400")]
fn inside_blocks() {
    assert_eq!(Solution::find_nth_digit(15), 2);
    assert_eq!(Solution::find_nth_digit(1000), 3);
    assert_eq!(Solution::find_nth_digit(2147483647), 2);
}
