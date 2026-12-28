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
