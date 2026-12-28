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
