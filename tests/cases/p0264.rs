struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0264")]
fn first_values() {
    assert_eq!(Solution::nth_ugly_number(1), 1);
    assert_eq!(Solution::nth_ugly_number(2), 2);
    assert_eq!(Solution::nth_ugly_number(6), 6);
    assert_eq!(Solution::nth_ugly_number(7), 8);
    assert_eq!(Solution::nth_ugly_number(10), 12);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0264")]
fn duplicates_and_upper_bound() {
    assert_eq!(Solution::nth_ugly_number(11), 15);
    assert_eq!(Solution::nth_ugly_number(15), 24);
    assert_eq!(Solution::nth_ugly_number(100), 1536);
    assert_eq!(Solution::nth_ugly_number(1690), 2123366400);
}
