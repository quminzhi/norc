struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0012")]
fn single_and_repeated_symbols() {
    assert_eq!(Solution::int_to_roman(1), "I");
    assert_eq!(Solution::int_to_roman(3), "III");
    assert_eq!(Solution::int_to_roman(58), "LVIII");
    assert_eq!(Solution::int_to_roman(2024), "MMXXIV");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0012")]
fn subtractive_pairs() {
    assert_eq!(Solution::int_to_roman(4), "IV");
    assert_eq!(Solution::int_to_roman(9), "IX");
    assert_eq!(Solution::int_to_roman(44), "XLIV");
    assert_eq!(Solution::int_to_roman(90), "XC");
    assert_eq!(Solution::int_to_roman(400), "CD");
    assert_eq!(Solution::int_to_roman(900), "CM");
    assert_eq!(Solution::int_to_roman(1994), "MCMXCIV");
    assert_eq!(Solution::int_to_roman(3999), "MMMCMXCIX");
}
