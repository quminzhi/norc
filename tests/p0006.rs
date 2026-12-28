// 6. Zigzag Conversion (Medium)
// https://leetcode.com/problems/zigzag-conversion/
//
// Place the characters of s down num_rows rows and then diagonally upward, reversing
// direction at the top and bottom. Read each row left to right, from top to bottom. Return
// the resulting string. The length and row count are both between 1 and 1,000. Letters,
// periods and commas are allowed.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn convert(s: String, num_rows: i32) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0006.rs");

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
