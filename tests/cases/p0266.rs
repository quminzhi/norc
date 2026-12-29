struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0266")]
fn rearrangement() {
    assert!(!Solution::can_permute_palindrome("code".to_owned()));
    assert!(Solution::can_permute_palindrome("aab".to_owned()));
    assert!(Solution::can_permute_palindrome("carerac".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0266")]
fn odd_counts() {
    assert!(Solution::can_permute_palindrome("a".to_owned()));
    assert!(Solution::can_permute_palindrome("aabbcc".to_owned()));
    assert!(!Solution::can_permute_palindrome("abcbaaz".to_owned()));
    assert!(!Solution::can_permute_palindrome("aaabbb".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0266")]
fn inserting_one_letter_can_repair_or_break_parity() {
    for (s, want) in [
        ("az", false),
        ("aza", true),
        ("azaz", true),
        ("azazz", true),
        ("azazzy", false),
        ("zaabzzb", true),
        ("zzzyyyxxx", false),
    ] {
        assert_eq!(Solution::can_permute_palindrome(s.into()), want, "{s}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0266")]
fn the_entire_alphabet_with_zero_one_or_many_odd_counts() {
    let alphabet = "abcdefghijklmnopqrstuvwxyz";
    let paired = alphabet.repeat(2);
    for (suffix, expected) in [
        ("", true),
        ("z", true),
        ("az", false),
        ("azaz", true),
        (alphabet, false),
    ] {
        assert_eq!(
            Solution::can_permute_palindrome(format!("{paired}{suffix}")),
            expected
        );
    }
}
