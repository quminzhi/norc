#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0211")]
fn wildcards_and_lengths() {
    let mut words = WordDictionary::new();
    for w in ["bad", "dad", "mad"] {
        words.add_word(w.into());
    }
    assert!(!words.search("pad".into()));
    assert!(words.search("bad".into()));
    assert!(words.search(".ad".into()));
    assert!(words.search("b..".into()));
    assert!(!words.search("..".into()));
    assert!(!words.search("b.da".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0211")]
fn prefixes_and_repeated_additions() {
    let mut words = WordDictionary::new();
    assert!(!words.search(".".into()));
    words.add_word("bee".into());
    assert!(!words.search("be".into()));
    words.add_word("b".into());
    words.add_word("b".into());
    assert!(words.search(".".into()));
    assert!(!words.search("..x".into()));
    assert!(words.search("..e".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0211")]
fn dots_can_match_different_branches_after_a_common_prefix() {
    let mut dict = WordDictionary::new();
    for word in ["azby", "baab", "byaz", "aabb", "baba"] {
        dict.add_word(word.into());
    }
    for (query, want) in [
        (".a.b", true),
        ("a..y", true),
        ("b..z", true),
        (".zb.", true),
        ("..ay", false),
        (".abz", false),
        ("aab.", true),
        ("a..", false),
        ("aabb.", false),
        (".y.b", false),
    ] {
        assert_eq!(dict.search(query.into()), want, "{query}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0211")]
fn exact_length_at_both_limits() {
    let mut dict = WordDictionary::new();
    dict.add_word("z".into());
    dict.add_word("a".repeat(25));
    assert!(dict.search("z".into()));
    assert!(dict.search(".".into()));
    assert!(!dict.search("a".into()));
    assert!(!dict.search("..".into()));
    assert!(dict.search(format!(".{}.", "a".repeat(23))));
    assert!(!dict.search(format!("{}b", "a".repeat(24))));
    assert!(!dict.search("a".repeat(24)));
}
