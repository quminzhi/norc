struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0161")]
fn exactly_one_edit() {
    assert!(!Solution::is_one_edit_distance("".into(), "".into()));
    assert!(!Solution::is_one_edit_distance(
        "same".into(),
        "same".into()
    ));
    assert!(Solution::is_one_edit_distance("a".into(), "A".into()));
    assert!(Solution::is_one_edit_distance("abc".into(), "axc".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0161")]
fn insert_or_delete_at_either_end_or_middle() {
    assert!(Solution::is_one_edit_distance("".into(), "1".into()));
    assert!(Solution::is_one_edit_distance("x".into(), "".into()));
    assert!(Solution::is_one_edit_distance("ab".into(), "cab".into()));
    assert!(Solution::is_one_edit_distance("cab".into(), "ab".into()));
    assert!(Solution::is_one_edit_distance("ab".into(), "acb".into()));
    assert!(Solution::is_one_edit_distance("abcd".into(), "abc".into()));
    assert!(Solution::is_one_edit_distance("abc".into(), "abcd".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0161")]
fn more_than_one_edit() {
    assert!(!Solution::is_one_edit_distance("ab".into(), "ba".into()));
    assert!(!Solution::is_one_edit_distance("abc".into(), "axcd".into()));
    assert!(!Solution::is_one_edit_distance("a".into(), "abc".into()));
    assert!(!Solution::is_one_edit_distance("cab".into(), "dog".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0161")]
fn repeated_characters_and_case_changes_are_symmetric() {
    for (a, b, expected) in [
        ("111", "1111", true),
        ("abbbbbc", "abbbbc", true),
        ("aA0b", "aA9b", true),
        ("aA0b", "aa9b", false),
        ("0123", "0132", false),
        ("aabb", "abab", false),
        ("rUst", "rUst", false),
    ] {
        assert_eq!(
            Solution::is_one_edit_distance(a.into(), b.into()),
            expected,
            "{a} -> {b}"
        );
        assert_eq!(
            Solution::is_one_edit_distance(b.into(), a.into()),
            expected,
            "{b} -> {a}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0161")]
fn nearly_identical_strings_at_the_length_limit() {
    let base = "x".repeat(9999);
    let full = format!("{base}y");
    assert!(Solution::is_one_edit_distance(base.clone(), full.clone()));
    assert!(Solution::is_one_edit_distance(
        full.clone(),
        format!("{base}Y")
    ));
    assert!(!Solution::is_one_edit_distance(
        full.clone(),
        format!("Y{base}")
    ));
    assert!(!Solution::is_one_edit_distance(full.clone(), full));
}
