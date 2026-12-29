struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0171")]
fn single_letters() {
    assert_eq!(Solution::title_to_number("A".into()), 1);
    assert_eq!(Solution::title_to_number("B".into()), 2);
    assert_eq!(Solution::title_to_number("Y".into()), 25);
    assert_eq!(Solution::title_to_number("Z".into()), 26);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0171")]
fn rollovers() {
    assert_eq!(Solution::title_to_number("AA".into()), 27);
    assert_eq!(Solution::title_to_number("AB".into()), 28);
    assert_eq!(Solution::title_to_number("AZ".into()), 52);
    assert_eq!(Solution::title_to_number("BA".into()), 53);
    assert_eq!(Solution::title_to_number("ZY".into()), 701);
    assert_eq!(Solution::title_to_number("ZZ".into()), 702);
    assert_eq!(Solution::title_to_number("AAA".into()), 703);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0171")]
fn longer_titles() {
    assert_eq!(Solution::title_to_number("ZZZ".into()), 18278);
    assert_eq!(Solution::title_to_number("AAAA".into()), 18279);
    assert_eq!(Solution::title_to_number("FXSHRXW".into()), i32::MAX);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0171")]
fn consecutive_numbers_for_all_two_letter_titles() {
    let mut expected = 27;
    for first in 'A'..='Z' {
        for second in 'A'..='Z' {
            assert_eq!(
                Solution::title_to_number(format!("{first}{second}")),
                expected,
                "{first}{second}"
            );
            expected += 1;
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0171")]
fn carry_boundaries_and_seven_digit_titles() {
    for (title, expected) in [
        ("AAZ", 728),
        ("ABA", 729),
        ("AZZ", 1378),
        ("BAA", 1379),
        ("XFD", 16384),
        ("ZZZZ", 475_254),
        ("AAAAA", 475_255),
        ("ZZZZZ", 12_356_630),
        ("AAAAAA", 12_356_631),
        ("ZZZZZZ", 321_272_406),
        ("AAAAAAA", 321_272_407),
        ("FXSHRXV", i32::MAX - 1),
    ] {
        assert_eq!(Solution::title_to_number(title.into()), expected, "{title}");
    }
}
