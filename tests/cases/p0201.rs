struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0201")]
fn overlapping_bits() {
    assert_eq!(Solution::range_bitwise_and(5, 7), 4);
    assert_eq!(Solution::range_bitwise_and(12, 15), 12);
    assert_eq!(Solution::range_bitwise_and(26, 30), 24);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0201")]
fn zero_and_equal_endpoints() {
    assert_eq!(Solution::range_bitwise_and(0, 0), 0);
    assert_eq!(Solution::range_bitwise_and(7, 7), 7);
    assert_eq!(Solution::range_bitwise_and(1, i32::MAX), 0);
    assert_eq!(Solution::range_bitwise_and(i32::MAX, i32::MAX), i32::MAX);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0201")]
fn power_of_two_boundaries() {
    assert_eq!(Solution::range_bitwise_and(7, 8), 0);
    assert_eq!(Solution::range_bitwise_and(8, 9), 8);
    assert_eq!(
        Solution::range_bitwise_and(1073741824, i32::MAX),
        1073741824
    );
}
