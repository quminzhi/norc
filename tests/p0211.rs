// 211. Design Add and Search Words Data Structure (Medium)
// https://leetcode.com/problems/design-add-and-search-words-data-structure/
//
// Maintain a dictionary of nonempty lowercase English words of length at most 25. add_word
// stores a word and search checks whether an entire stored word matches a pattern. Each of at
// most two dots in a pattern matches exactly one letter.

#[cfg(not(feature = "reference"))]
struct WordDictionary {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl WordDictionary {
    fn new() -> Self {
        todo!()
    }
    fn add_word(&mut self, word: String) {
        todo!()
    }
    fn search(&self, word: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0211.rs");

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
