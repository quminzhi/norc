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
