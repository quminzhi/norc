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
