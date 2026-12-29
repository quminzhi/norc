struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0125")]
fn mixed_case_and_punctuation() {
    assert!(Solution::is_palindrome(
        "A man, a plan, a canal: Panama".into()
    ));
    assert!(!Solution::is_palindrome("race a car".into()));
    assert!(Solution::is_palindrome("No 'x' in Nixon!".into()));
    assert!(Solution::is_palindrome("ab_a".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0125")]
fn digits_are_significant() {
    assert!(!Solution::is_palindrome("0P".into()));
    assert!(Solution::is_palindrome("1a2a1".into()));
    assert!(!Solution::is_palindrome("9,0#1".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0125")]
fn short_or_empty_reading() {
    assert!(Solution::is_palindrome(" ".into()));
    assert!(Solution::is_palindrome("!!!".into()));
    assert!(Solution::is_palindrome("a".into()));
    assert!(!Solution::is_palindrome("aB".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0125")]
fn mixed_printable_ascii_near_letter_and_digit_boundaries() {
    for (input, expected) in [
        ("[Z]~z", true),
        ("A@0_a", true),
        ("0:9;0", true),
        ("xY9xy", false),
        ("Az_za", true),
        ("^B1c1b^", true),
        ("a1b a", false),
        ("abc#c2ba", false),
        ("9__0", false),
    ] {
        assert_eq!(Solution::is_palindrome(input.into()), expected, "{input:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0125")]
fn maximum_length_punctuation_and_late_mismatches() {
    assert!(Solution::is_palindrome("!".repeat(200_000)));
    assert!(Solution::is_palindrome(format!(
        "a{}A",
        "_".repeat(199_998)
    )));
    assert!(!Solution::is_palindrome(format!(
        "{}01{}",
        "X".repeat(99_999),
        "x".repeat(99_999)
    )));
}
