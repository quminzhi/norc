// 168. Excel Sheet Column Title (Easy)
// https://leetcode.com/problems/excel-sheet-column-title/
//
// Convert a one-based spreadsheet column number to its uppercase English title. Columns 1
// through 26 use A through Z. Next come AA, AB and so on through AZ, BA and eventually ZZ,
// followed by AAA. The column number is a positive signed 32-bit integer.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn convert_to_title(column_number: i32) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0168.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0168")]
fn single_letters() {
    assert_eq!(Solution::convert_to_title(1), "A");
    assert_eq!(Solution::convert_to_title(2), "B");
    assert_eq!(Solution::convert_to_title(25), "Y");
    assert_eq!(Solution::convert_to_title(26), "Z");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0168")]
fn rollovers() {
    assert_eq!(Solution::convert_to_title(27), "AA");
    assert_eq!(Solution::convert_to_title(28), "AB");
    assert_eq!(Solution::convert_to_title(52), "AZ");
    assert_eq!(Solution::convert_to_title(53), "BA");
    assert_eq!(Solution::convert_to_title(701), "ZY");
    assert_eq!(Solution::convert_to_title(702), "ZZ");
    assert_eq!(Solution::convert_to_title(703), "AAA");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0168")]
fn longer_titles() {
    assert_eq!(Solution::convert_to_title(18278), "ZZZ");
    assert_eq!(Solution::convert_to_title(18279), "AAAA");
    assert_eq!(Solution::convert_to_title(i32::MAX), "FXSHRXW");
}
