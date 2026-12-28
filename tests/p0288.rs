// 288. Unique Word Abbreviation (Medium)
// https://leetcode.com/problems/unique-word-abbreviation/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// A word longer than two letters abbreviates to its first letter, its count of omitted
// letters, and its last letter. Words of length one or two stay intact. For a dictionary of
// nonempty lowercase English words, is_unique is true when no different dictionary word has
// the same abbreviation. Repeated copies of the query word are harmless.

#[cfg(not(feature = "reference"))]
struct ValidWordAbbr {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl ValidWordAbbr {
    fn new(dictionary: Vec<String>) -> Self {
        todo!()
    }
    fn is_unique(&self, word: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0288.rs");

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
