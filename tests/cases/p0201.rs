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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0201")]
fn all_byte_intervals_match_a_running_and() {
    for left in 0..=255 {
        let mut expected = left;
        for right in left..=255 {
            expected &= right;
            assert_eq!(
                Solution::range_bitwise_and(left, right),
                expected,
                "[{left}, {right}]"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0201")]
fn narrow_intervals_at_the_top_of_i32() {
    for bits in 1..=30 {
        let left = i32::MAX - ((1 << bits) - 1);
        assert_eq!(Solution::range_bitwise_and(left, i32::MAX), left);
        let boundary = 1 << bits;
        assert_eq!(Solution::range_bitwise_and(boundary - 1, boundary), 0);
    }
}
