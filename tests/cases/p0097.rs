struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0097")]
fn ambiguous_prefixes() {
    assert!(Solution::is_interleave(
        "aabcc".into(),
        "dbbca".into(),
        "aadbbcbcac".into()
    ));
    assert!(!Solution::is_interleave(
        "aabcc".into(),
        "dbbca".into(),
        "aadbbbaccc".into()
    ));
    assert!(Solution::is_interleave(
        "aa".into(),
        "ab".into(),
        "abaa".into()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0097")]
fn empty_sources() {
    assert!(Solution::is_interleave("".into(), "".into(), "".into()));
    assert!(Solution::is_interleave(
        "".into(),
        "abc".into(),
        "abc".into()
    ));
    assert!(!Solution::is_interleave(
        "abc".into(),
        "".into(),
        "acb".into()
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0097")]
fn length_and_relative_order() {
    assert!(!Solution::is_interleave("a".into(), "b".into(), "a".into()));
    assert!(!Solution::is_interleave(
        "a".into(),
        "b".into(),
        "abc".into()
    ));
    assert!(Solution::is_interleave(
        "ab".into(),
        "cd".into(),
        "acdb".into()
    ));
    assert!(!Solution::is_interleave(
        "ab".into(),
        "cd".into(),
        "adbc".into()
    ));
}
