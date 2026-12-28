// 393. UTF-8 Validation (Medium)
// https://leetcode.com/problems/utf-8-validation/
//
// Decide whether the bytes form a sequence of valid UTF-8 bit patterns. A leading byte is
// 0xxxxxxx, 110xxxxx, 1110xxxx or 11110xxx and starts a sequence of 1, 2, 3 or 4 bytes
// respectively. Each continuation must be 10xxxxxx. Check only these structural rules, not
// Unicode scalar validity. Each input integer is in 0..=255.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn valid_utf8(data: Vec<i32>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0393.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0393")]
fn widths() {
    assert!(Solution::valid_utf8(vec![0, 127]));
    assert!(Solution::valid_utf8(vec![197, 130, 1]));
    assert!(Solution::valid_utf8(vec![226, 130, 172]));
    assert!(Solution::valid_utf8(vec![240, 159, 152, 128]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0393")]
fn broken_sequences() {
    assert!(!Solution::valid_utf8(vec![235, 140, 4]));
    assert!(!Solution::valid_utf8(vec![128]));
    assert!(!Solution::valid_utf8(vec![255]));
    assert!(!Solution::valid_utf8(vec![248, 128, 128, 128, 128]));
    assert!(!Solution::valid_utf8(vec![1, 240, 159, 152]));
}
