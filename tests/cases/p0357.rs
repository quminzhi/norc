struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0357")]
fn zero_and_short_lengths() {
    assert_eq!(Solution::count_numbers_with_unique_digits(0), 1);
    assert_eq!(Solution::count_numbers_with_unique_digits(1), 10);
    assert_eq!(Solution::count_numbers_with_unique_digits(2), 91);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0357")]
fn larger_lengths() {
    assert_eq!(Solution::count_numbers_with_unique_digits(3), 739);
    assert_eq!(Solution::count_numbers_with_unique_digits(4), 5275);
    assert_eq!(Solution::count_numbers_with_unique_digits(8), 2345851);
}
