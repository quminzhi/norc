struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0318")]
fn disjoint_pairs() {
    assert_eq!(
        Solution::max_product(vec![
            "abcw".to_owned(),
            "baz".to_owned(),
            "foo".to_owned(),
            "bar".to_owned(),
            "xtfn".to_owned(),
            "abcdef".to_owned()
        ]),
        16
    );
    assert_eq!(
        Solution::max_product(vec![
            "a".to_owned(),
            "ab".to_owned(),
            "abc".to_owned(),
            "d".to_owned(),
            "cd".to_owned(),
            "bcd".to_owned(),
            "abcd".to_owned()
        ]),
        4
    );
    assert_eq!(
        Solution::max_product(vec!["aaaa".to_owned(), "bbbbb".to_owned()]),
        20
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0318")]
fn overlap_and_repetition() {
    assert_eq!(
        Solution::max_product(vec!["a".to_owned(), "aa".to_owned(), "aaa".to_owned()]),
        0
    );
    assert_eq!(
        Solution::max_product(vec!["ab".to_owned(), "bc".to_owned(), "ca".to_owned()]),
        0
    );
    assert_eq!(
        Solution::max_product(vec![
            "xyz".to_owned(),
            "xyz".to_owned(),
            "xx".to_owned(),
            "yy".to_owned()
        ]),
        4
    );
    assert_eq!(
        Solution::max_product(vec!["z".to_owned(), "a".to_owned()]),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0318")]
fn same_letter_set_different_lengths() {
    for (words, expected) in [
        (vec!["ab", "baba", "cc", "de"], 8),
        (vec!["aaaaa", "ab", "bbb", "a"], 15),
        (vec!["ab", "bc", "ca", "xyz", "zyx"], 6),
        (vec!["abcde", "abc", "de"], 6),
        (vec!["az", "za", "zzz", "zzzaz"], 0),
    ] {
        let input = words.into_iter().map(String::from).collect();
        assert_eq!(Solution::max_product(input), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0318")]
fn maximum_lengths_and_late_disjoint_candidates() {
    let mut words = vec!["az".into(); 998];
    words.push("a".repeat(1000));
    words.push("z".repeat(1000));
    assert_eq!(Solution::max_product(words), 1_000_000);
    assert_eq!(
        Solution::max_product(vec!["z".repeat(1000), format!("{}z", "a".repeat(999))]),
        0
    );
}
