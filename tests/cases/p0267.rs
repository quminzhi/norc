struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0267")]
fn different_centers() {
    let mut items = Solution::generate_palindromes("aabb".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["abba".to_owned(), "baab".to_owned()]);
    let mut items = Solution::generate_palindromes("aabbc".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["abcba".to_owned(), "bacab".to_owned()]);
    let mut items = Solution::generate_palindromes("aac".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["aca".to_owned()]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0267")]
fn impossible_and_identical() {
    let mut items = Solution::generate_palindromes("abc".to_owned());
    items.sort_unstable();
    assert_eq!(items, Vec::<String>::new());
    let mut items = Solution::generate_palindromes("zzzz".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["zzzz".to_owned()]);
    let mut items = Solution::generate_palindromes("a".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["a".to_owned()]);
    let mut items = Solution::generate_palindromes("aaaabb".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "aabbaa".to_owned(),
            "abaaba".to_owned(),
            "baaaab".to_owned()
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0267")]
fn impossible_parity_survives_many_pairs() {
    for text in ["ab", "aaabbb", "zzzzaabbcd", "abcdabcdab", "xxxxxyyyyyzzzz"] {
        assert!(
            Solution::generate_palindromes(text.into()).is_empty(),
            "{text}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0267")]
fn independent_count_length_symmetry_and_letter_preservation() {
    // A permutation of half the paired letters determines each result uniquely.
    for (text, expected) in [
        ("aa", 1),
        ("aaabb", 2),
        ("abcabc", 6),
        ("baabcac", 6),
        ("aabbccddzz", 120),
        ("aaaaaaaabbbbbbbb", 70),
        ("aabbccddeeffgghh", 40320),
    ] {
        let mut letters = text.as_bytes().to_vec();
        letters.sort_unstable();
        let results = Solution::generate_palindromes(text.into());
        assert_eq!(results.len(), expected, "{text}");
        let mut seen = std::collections::HashSet::new();
        for word in results {
            assert!(word.bytes().eq(word.bytes().rev()), "{word}");
            let mut sorted = word.as_bytes().to_vec();
            sorted.sort_unstable();
            assert_eq!(sorted, letters);
            assert!(seen.insert(word), "duplicate for {text}");
        }
    }
}
