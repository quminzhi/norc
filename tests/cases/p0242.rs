struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0242")]
fn permutations() {
    assert!(Solution::is_anagram(
        "anagram".to_owned(),
        "nagaram".to_owned()
    ));
    assert!(Solution::is_anagram("z".to_owned(), "z".to_owned()));
    assert!(Solution::is_anagram("abba".to_owned(), "baba".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0242")]
fn different_counts() {
    assert!(!Solution::is_anagram("rat".to_owned(), "car".to_owned()));
    assert!(!Solution::is_anagram("aa".to_owned(), "a".to_owned()));
    assert!(!Solution::is_anagram("aba".to_owned(), "abb".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0242")]
fn same_set_or_same_byte_sum_is_not_enough() {
    for (a, b) in [
        ("ab", "baaa"),
        ("abc", "bbb"),
        ("ad", "bc"),
        ("aabcc", "abbcc"),
        ("az", "by"),
        ("z", "a"),
    ] {
        assert!(!Solution::is_anagram(a.into(), b.into()), "{a} {b}");
        assert!(!Solution::is_anagram(b.into(), a.into()), "{b} {a}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0242")]
fn entire_alphabet_and_large_multiplicities() {
    let alphabet = "abcdefghijklmnopqrstuvwxyz";
    for n in [1, 11, 256, 1000] {
        let forward = alphabet.repeat(n);
        let mut backward: String = forward.chars().rev().collect();
        assert!(Solution::is_anagram(forward.clone(), backward.clone()));
        backward.replace_range(..1, "a");
        assert!(!Solution::is_anagram(forward, backward));
    }
}
