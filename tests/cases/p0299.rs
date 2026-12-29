struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0299")]
fn mixed_matches() {
    assert_eq!(
        Solution::get_hint("1807".to_owned(), "7810".to_owned()),
        "1A3B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("1123".to_owned(), "0111".to_owned()),
        "1A1B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("1122".to_owned(), "2211".to_owned()),
        "0A4B".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0299")]
fn limits_and_repetition() {
    assert_eq!(
        Solution::get_hint("1".to_owned(), "1".to_owned()),
        "1A0B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("0".to_owned(), "1".to_owned()),
        "0A0B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("1122".to_owned(), "0001".to_owned()),
        "0A1B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("0001".to_owned(), "1000".to_owned()),
        "2A2B".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0299")]
fn repeated_digits_cannot_be_used_twice() {
    for (secret, guess, result) in [
        ("0000", "0011", "2A0B"),
        ("1234", "1111", "1A0B"),
        ("12345", "54321", "1A4B"),
        ("0099", "9900", "0A4B"),
        ("1212", "2111", "1A2B"),
        ("2333", "3222", "0A2B"),
    ] {
        assert_eq!(
            Solution::get_hint(secret.into(), guess.into()),
            result,
            "{secret}, {guess}"
        );
        assert_eq!(Solution::get_hint(guess.into(), secret.into()), result);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0299")]
fn multi_digit_counts_and_leading_zeroes() {
    let digits = "0123456789".repeat(100);
    assert_eq!(
        Solution::get_hint(digits.clone(), digits.clone()),
        "1000A0B"
    );
    assert_eq!(
        Solution::get_hint(digits.clone(), "1234567890".repeat(100)),
        "0A1000B"
    );
    assert_eq!(
        Solution::get_hint(
            digits,
            format!("{}{}", "0123456789".repeat(50), "9876543210".repeat(50))
        ),
        "500A500B"
    );
}
