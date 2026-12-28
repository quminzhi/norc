// 208. Implement Trie (Prefix Tree) (Medium)
// https://leetcode.com/problems/implement-trie-prefix-tree/
//
// Store nonempty lowercase English words of length up to 2,000. insert adds a word, search
// checks exact membership, and starts_with checks whether any stored word begins with a given
// nonempty prefix. Repeating an insertion has no extra effect.

#[cfg(not(feature = "reference"))]
struct Trie {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Trie {
    fn new() -> Self {
        todo!()
    }
    fn insert(&mut self, word: String) {
        todo!()
    }
    fn search(&self, word: String) -> bool {
        todo!()
    }
    fn starts_with(&self, prefix: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0208.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0208")]
fn prefix_is_not_a_word() {
    let mut trie = Trie::new();
    assert!(!trie.starts_with("a".into()));
    trie.insert("apple".into());
    assert!(trie.search("apple".into()));
    assert!(!trie.search("app".into()));
    assert!(trie.starts_with("app".into()));
    trie.insert("app".into());
    assert!(trie.search("app".into()));
    assert!(trie.search("apple".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0208")]
fn branches_and_repeated_insertions() {
    let mut trie = Trie::new();
    for word in ["car", "cart", "cat", "car", "z"] {
        trie.insert(word.into());
    }
    assert!(trie.search("car".into()));
    assert!(trie.search("cat".into()));
    assert!(trie.starts_with("z".into()));
    assert!(!trie.search("ca".into()));
    assert!(!trie.starts_with("cats".into()));
    assert!(!trie.starts_with("dog".into()));
}
