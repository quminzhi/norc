struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0258")]
fn single_digits() {
    assert_eq!(Solution::add_digits(0), 0);
    assert_eq!(Solution::add_digits(1), 1);
    assert_eq!(Solution::add_digits(9), 9);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0258")]
fn multiple_rounds() {
    assert_eq!(Solution::add_digits(38), 2);
    assert_eq!(Solution::add_digits(99), 9);
    assert_eq!(Solution::add_digits(100), 1);
    assert_eq!(Solution::add_digits(999999999), 9);
    assert_eq!(Solution::add_digits(i32::MAX), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0258")]
fn multiples_of_nine_and_neighbors() {
    for multiple in [18, 90, 900, 9000, 900_000_000, 2_147_483_637] {
        for (offset, expected) in [(-1, 8), (0, 9), (1, 1)] {
            assert_eq!(Solution::add_digits(multiple + offset), expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0258")]
fn small_inputs_match_repeated_decimal_sums() {
    for n in 0..=1024 {
        let mut total = n;
        while total >= 10 {
            total = total.to_string().bytes().map(|b| i32::from(b - b'0')).sum();
        }
        assert_eq!(Solution::add_digits(n), total, "n={n}");
    }
}
