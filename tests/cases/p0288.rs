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
