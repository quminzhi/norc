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
