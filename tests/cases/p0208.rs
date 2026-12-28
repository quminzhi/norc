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
