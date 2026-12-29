struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0006")]
fn diagonal_placement() {
    assert_eq!(
        Solution::convert("PAYPALISHIRING".to_owned(), 3),
        "PAHNAPLSIIGYIR"
    );
    assert_eq!(
        Solution::convert("PAYPALISHIRING".to_owned(), 4),
        "PINALSIGYAHRPI"
    );
    assert_eq!(Solution::convert("ABCDE".to_owned(), 2), "ACEBD");
    assert_eq!(Solution::convert("A,B.C".to_owned(), 3), "AC,.B");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0006")]
fn no_reordering() {
    assert_eq!(Solution::convert("ABC".to_owned(), 1), "ABC");
    assert_eq!(Solution::convert("A".to_owned(), 1), "A");
    assert_eq!(Solution::convert("abc".to_owned(), 3), "abc");
    assert_eq!(Solution::convert("abc".to_owned(), 6), "abc");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0006")]
fn rows_across_cycle_boundaries() {
    for (s, n, expected) in [
        ("ABCDE", 4, "ABCED"),
        ("ABCDEF", 4, "ABFCED"),
        ("ABCDEFG", 4, "AGBFCED"),
        ("ABCDEFGH", 4, "AGBFHCED"),
        ("ABCDEFGHIJK", 5, "AIBHJCGKDFE"),
    ] {
        assert_eq!(Solution::convert(s.into(), n), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0006")]
fn punctuation_and_extreme_row_counts() {
    assert_eq!(Solution::convert("a.b,c.d".into(), 2), "abcd.,.");
    assert_eq!(Solution::convert(".a,b.".into(), 3), "..ab,");
    assert_eq!(
        Solution::convert("aB".repeat(500), 2),
        format!("{}{}", "a".repeat(500), "B".repeat(500))
    );
    let full = "abcd".repeat(250);
    assert_eq!(Solution::convert(full.clone(), 1_000), full);
}
