struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0013")]
fn single_and_repeated_symbols() {
    assert_eq!(Solution::roman_to_int("I".to_owned()), 1);
    assert_eq!(Solution::roman_to_int("III".to_owned()), 3);
    assert_eq!(Solution::roman_to_int("LVIII".to_owned()), 58);
    assert_eq!(Solution::roman_to_int("MMXXIV".to_owned()), 2024);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0013")]
fn subtractive_pairs() {
    assert_eq!(Solution::roman_to_int("IV".to_owned()), 4);
    assert_eq!(Solution::roman_to_int("IX".to_owned()), 9);
    assert_eq!(Solution::roman_to_int("XLIV".to_owned()), 44);
    assert_eq!(Solution::roman_to_int("XC".to_owned()), 90);
    assert_eq!(Solution::roman_to_int("CD".to_owned()), 400);
    assert_eq!(Solution::roman_to_int("CM".to_owned()), 900);
    assert_eq!(Solution::roman_to_int("MCMXCIV".to_owned()), 1994);
    assert_eq!(Solution::roman_to_int("MMMCMXCIX".to_owned()), 3999);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0013")]
fn mixed_subtractive_places_and_maximum_length() {
    for (s, n) in [
        ("CDXLIV", 444),
        ("CMXCIX", 999),
        ("MCMIX", 1_909),
        ("MMMDCCCLXXXVIII", 3_888),
        ("MMCDXC", 2_490),
    ] {
        assert_eq!(Solution::roman_to_int(s.into()), n);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0013")]
fn suffixes_on_each_side_of_a_subtractive_pair() {
    for (prefix, base) in [
        ("", 0),
        ("XL", 40),
        ("XC", 90),
        ("CD", 400),
        ("CM", 900),
        ("MMMCMXC", 3_990),
    ] {
        for (suffix, unit) in [("III", 3), ("IV", 4), ("V", 5), ("VIII", 8), ("IX", 9)] {
            assert_eq!(
                Solution::roman_to_int(format!("{prefix}{suffix}")),
                base + unit
            );
        }
    }
}
