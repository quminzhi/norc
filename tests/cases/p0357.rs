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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0357")]
fn six_and_seven_digit_limits() {
    assert_eq!(Solution::count_numbers_with_unique_digits(6), 168571);
    assert_eq!(Solution::count_numbers_with_unique_digits(7), 712891);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0357")]
fn enumerate_all_numbers_below_one_hundred_thousand() {
    let expected = (0..100_000)
        .filter(|&x| {
            let mut n = x;
            let mut seen = 0;
            while n > 0 {
                let bit = 1 << (n % 10);
                if seen & bit != 0 {
                    return false;
                }
                seen |= bit;
                n /= 10;
            }
            true
        })
        .count();
    assert_eq!(
        Solution::count_numbers_with_unique_digits(5),
        expected as i32
    );
}
