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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0208")]
fn branch_points_become_words_in_any_order() {
    let mut trie = Trie::new();
    for word in ["zipper", "zig", "zinc", "zip", "z", "zoo", "zipper"] {
        trie.insert(word.into());
    }
    for (query, exact, prefix) in [
        ("z", true, true),
        ("zi", false, true),
        ("zip", true, true),
        ("zipp", false, true),
        ("zipper", true, true),
        ("zips", false, false),
        ("zig", true, true),
        ("zin", false, true),
        ("zing", false, false),
        ("zoo", true, true),
        ("za", false, false),
    ] {
        assert_eq!(trie.search(query.into()), exact, "search {query}");
        assert_eq!(trie.starts_with(query.into()), prefix, "prefix {query}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0208")]
fn long_words_share_all_but_the_last_edge() {
    // Dropping a nested trie may recurse through all 2,000 nodes.
    std::thread::Builder::new()
        .stack_size(4 * 1024 * 1024)
        .spawn(|| {
            let mut trie = Trie::new();
            let prefix = "a".repeat(1999);
            for suffix in ["a", "z"] {
                trie.insert(format!("{prefix}{suffix}"));
            }
            assert!(trie.starts_with(prefix.clone()));
            assert!(!trie.search(prefix.clone()));
            assert!(trie.search(format!("{prefix}a")));
            assert!(trie.search(format!("{prefix}z")));
            assert!(!trie.starts_with(format!("{prefix}b")));
        })
        .unwrap()
        .join()
        .unwrap();
}
