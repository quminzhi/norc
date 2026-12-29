struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0205")]
fn consistent_mapping() {
    assert!(Solution::is_isomorphic("egg".to_owned(), "add".to_owned()));
    assert!(Solution::is_isomorphic(
        "paper".to_owned(),
        "title".to_owned()
    ));
    assert!(Solution::is_isomorphic("abc".to_owned(), "abc".to_owned()));
    assert!(Solution::is_isomorphic("A!A".to_owned(), "1 1".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0205")]
fn inconsistent_in_either_direction() {
    assert!(!Solution::is_isomorphic("foo".to_owned(), "bar".to_owned()));
    assert!(!Solution::is_isomorphic("ab".to_owned(), "aa".to_owned()));
    assert!(!Solution::is_isomorphic("aa".to_owned(), "ab".to_owned()));
    assert!(!Solution::is_isomorphic(
        "badc".to_owned(),
        "baba".to_owned()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0205")]
fn short_strings_match_the_same_equality_pattern() {
    let words: Vec<String> = (0..81)
        .map(|n| {
            (0..4)
                .map(|i| ['x', '1', 'X'][n / 3_usize.pow(i) % 3])
                .collect()
        })
        .collect();
    for a in &words {
        for b in &words {
            let expected = (0..4).all(|i| {
                (0..i).all(|j| {
                    (a.as_bytes()[i] == a.as_bytes()[j]) == (b.as_bytes()[i] == b.as_bytes()[j])
                })
            });
            assert_eq!(
                Solution::is_isomorphic(a.clone(), b.clone()),
                expected,
                "{a} -> {b}"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0205")]
fn full_ascii_domain_and_a_late_conflict() {
    // NUL is a valid character on either side of the mapping.
    assert!(!Solution::is_isomorphic("aa".into(), "\0x".into()));
    assert!(!Solution::is_isomorphic("\0x".into(), "aa".into()));
    let a: String = (0..=127).map(char::from).collect();
    let b: String = a.chars().rev().collect();
    assert!(Solution::is_isomorphic(a.clone(), b.clone()));
    assert!(Solution::is_isomorphic(a.repeat(2), b.repeat(2)));
    let mut conflict = b.repeat(2);
    conflict.pop();
    conflict.push('!');
    assert!(!Solution::is_isomorphic(a.repeat(2), conflict));
}
