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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0097")]
fn all_binary_targets_for_two_ambiguous_sources() {
    let (a, b) = ("aba", "baa");
    for bits in 0..64 {
        let target: String = (0..6)
            .map(|i| if bits & (1 << i) == 0 { 'a' } else { 'b' })
            .collect();
        // A mask assigns positions to the first source. The rest belong to the second.
        let possible = (0..64).any(|mask| {
            let (left, right): (Vec<_>, Vec<_>) = (0..6).partition(|i| mask & (1 << i) != 0);
            left.into_iter().map(|i| target.as_bytes()[i]).eq(a.bytes())
                && right
                    .into_iter()
                    .map(|i| target.as_bytes()[i])
                    .eq(b.bytes())
        });
        assert_eq!(
            Solution::is_interleave(a.into(), b.into(), target.clone()),
            possible,
            "{target}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0097")]
fn long_identical_prefixes_with_suffix_constraints() {
    let a = "a".repeat(99) + "b";
    let b = "a".repeat(99) + "c";
    for (target, expected) in [
        ("a".repeat(198) + "bc", true),
        ("a".repeat(198) + "cb", true),
        (format!("{a}{b}"), true),
        // The b must have at least 99 copies of a before it.
        (format!("{}b{}c", "a".repeat(98), "a".repeat(100)), false),
        ("a".repeat(198) + "bb", false),
    ] {
        assert_eq!(
            Solution::is_interleave(a.clone(), b.clone(), target.clone()),
            expected,
            "{target}"
        );
    }
}
