#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0288")]
fn ambiguous_and_absent() {
    let d = ValidWordAbbr::new(vec![
        "deer".into(),
        "door".into(),
        "cake".into(),
        "card".into(),
    ]);
    assert!(!d.is_unique("dear".into()));
    assert!(!d.is_unique("deer".into()));
    assert!(!d.is_unique("cane".into()));
    assert!(d.is_unique("cart".into()));
    assert!(d.is_unique("cake".into()));
    assert!(d.is_unique("deers".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0288")]
fn short_words_and_duplicate_entries() {
    let d = ValidWordAbbr::new(vec![
        "a".into(),
        "it".into(),
        "it".into(),
        "dog".into(),
        "dog".into(),
    ]);
    assert!(d.is_unique("a".into()));
    assert!(d.is_unique("it".into()));
    assert!(d.is_unique("dog".into()));
    assert!(!d.is_unique("dig".into()));
    assert!(d.is_unique("dg".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0288")]
fn collisions_stay_ambiguous_after_reinserting_a_word() {
    for words in [
        ["cat", "cut", "cat"],
        ["cut", "cut", "cat"],
        ["cat", "cat", "cut"],
    ] {
        let d = ValidWordAbbr::new(words.into_iter().map(String::from).collect());
        for query in ["cat", "cot", "cut"] {
            assert!(!d.is_unique(query.into()), "{query}");
        }
        assert!(d.is_unique("cart".into()));
        assert!(d.is_unique("cap".into()));
        assert!(d.is_unique("bat".into()));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0288")]
fn abbreviation_length_can_have_multiple_digits() {
    let d = ValidWordAbbr::new(vec!["abcdefghijkl".into(), "al".into(), "a".into()]);
    assert!(!d.is_unique("azzzzzzzzzzl".into()));
    for word in [
        "a",
        "al",
        "all",
        "abcdefghijkl",
        "abcdeghijkl",
        "abcdefghijklm",
    ] {
        assert!(d.is_unique(word.into()), "{word}");
    }
}
