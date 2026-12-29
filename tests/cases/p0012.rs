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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0012")]
fn mixed_subtractive_places_and_maximum_length() {
    for (n, s) in [
        (444, "CDXLIV"),
        (999, "CMXCIX"),
        (1_909, "MCMIX"),
        (3_888, "MMMDCCCLXXXVIII"),
        (2_490, "MMCDXC"),
    ] {
        assert_eq!(Solution::int_to_roman(n), s);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0012")]
fn all_numbers_by_decimal_place() {
    let thousands = ["", "M", "MM", "MMM"];
    let hundreds = ["", "C", "CC", "CCC", "CD", "D", "DC", "DCC", "DCCC", "CM"];
    let tens = ["", "X", "XX", "XXX", "XL", "L", "LX", "LXX", "LXXX", "XC"];
    let units = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
    for n in 1..=3999 {
        let expected = [
            thousands[n / 1000],
            hundreds[n / 100 % 10],
            tens[n / 10 % 10],
            units[n % 10],
        ]
        .concat();
        assert_eq!(Solution::int_to_roman(n as i32), expected, "{n}");
    }
}
