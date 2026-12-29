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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0400")]
fn early_digits_match_the_concatenated_text() {
    let digits: String = (1..=1200).map(|i| i.to_string()).collect();
    for (i, b) in digits.bytes().enumerate() {
        assert_eq!(
            Solution::find_nth_digit(i as i32 + 1),
            i32::from(b - b'0'),
            "position {}",
            i + 1
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0400")]
fn transition_from_nines_to_the_next_power_of_ten() {
    // Each block ends at a number made entirely of nines.
    for (width, end) in [
        (3, 2889),
        (4, 38889),
        (5, 488889),
        (6, 5888889),
        (7, 68888889),
        (8, 788888889),
    ] {
        for i in 0..width {
            assert_eq!(Solution::find_nth_digit(end - i), 9);
            assert_eq!(Solution::find_nth_digit(end + i + 2), 0);
        }
        assert_eq!(Solution::find_nth_digit(end + 1), 1);
        assert_eq!(Solution::find_nth_digit(end + width + 2), 1);
    }
}
