struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0306")]
fn valid_sequences() {
    assert!(Solution::is_additive_number("112358".to_owned()));
    assert!(Solution::is_additive_number("199100199".to_owned()));
    assert!(Solution::is_additive_number("000".to_owned()));
    assert!(Solution::is_additive_number("101".to_owned()));
    assert!(Solution::is_additive_number("12122436".to_owned()));
    assert!(Solution::is_additive_number(
        "429496729614294967297".to_owned()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0306")]
fn invalid_boundaries() {
    assert!(!Solution::is_additive_number("12".to_owned()));
    assert!(!Solution::is_additive_number("0123".to_owned()));
    assert!(!Solution::is_additive_number("1023".to_owned()));
    assert!(!Solution::is_additive_number("112359".to_owned()));
    assert!(!Solution::is_additive_number("1203".to_owned()));
    assert!(!Solution::is_additive_number("0001".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0306")]
fn carries_zero_terms_and_long_operands() {
    for (a, b) in [(0u64, 5), (10, 0), (999, 1), (12, 34), (99, 99), (1, 9999)] {
        let c = a + b;
        let d = b + c;
        let s = format!("{a}{b}{c}{d}{}", c + d);
        assert!(Solution::is_additive_number(s.clone()), "{s}");
    }
    let long = 12_345_678_901_234_567_u64;
    assert!(Solution::is_additive_number(format!("{long}1{}", long + 1)));
    assert!(Solution::is_additive_number("0".repeat(35)));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0306")]
fn incomplete_final_terms_and_leading_zero_traps() {
    for s in [
        "0",
        "00",
        "0102",
        "1123581",
        "10102",
        "199100198",
        "12003",
        "99999999999999999999999999999999999",
    ] {
        assert!(!Solution::is_additive_number(s.into()), "{s}");
    }
}
