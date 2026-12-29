// 393. UTF-8 Validation (Medium)
// https://leetcode.com/problems/utf-8-validation/
//
// Decide whether the bytes form a sequence of valid UTF-8 bit patterns. A leading byte is
// 0xxxxxxx, 110xxxxx, 1110xxxx or 11110xxx and starts a sequence of 1, 2, 3 or 4 bytes
// respectively. Each continuation must be 10xxxxxx. Check only these structural rules, not
// Unicode scalar validity. Each input integer is in 0..=255.

#[allow(unused_variables)]
impl Solution {
    pub fn valid_utf8(data: Vec<i32>) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0393.rs");
