struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0345")]
fn mixed_case_and_punctuation() {
    assert_eq!(Solution::reverse_vowels("IceCreAm".to_owned()), "AceCreIm");
    assert_eq!(Solution::reverse_vowels("leetcode".to_owned()), "leotcede");
    assert_eq!(Solution::reverse_vowels("a,E!".to_owned()), "E,a!");
    assert_eq!(Solution::reverse_vowels("Aa".to_owned()), "aA");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0345")]
fn few_or_all_vowels() {
    assert_eq!(Solution::reverse_vowels("x".to_owned()), "x");
    assert_eq!(Solution::reverse_vowels("rhythm".to_owned()), "rhythm");
    assert_eq!(Solution::reverse_vowels("a".to_owned()), "a");
    assert_eq!(Solution::reverse_vowels("aeiou".to_owned()), "uoiea");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0345")]
fn punctuation_spaces_and_consonants_keep_their_positions() {
    for (s, expected) in [
        ("U y a!", "a y U!"),
        ("rUst", "rUst"),
        ("A..e--I", "I..e--A"),
        ("yY!AEIOU?", "yY!UOIEA?"),
        ("aAaae", "eaaAa"),
        ("o1e2U3i", "i1U2e3o"),
    ] {
        assert_eq!(Solution::reverse_vowels(s.into()), expected, "{s}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0345")]
fn every_vowel_pair_moves_across_a_consonant_run() {
    for a in "aAeEiIoOuU".chars() {
        for b in "aAeEiIoOuU".chars() {
            assert_eq!(
                Solution::reverse_vowels(format!("[{a}xyz{b}]")),
                format!("[{b}xyz{a}]")
            );
        }
    }
}
