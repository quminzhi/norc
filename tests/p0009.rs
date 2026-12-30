// 9. Palindrome Number (Easy)
// https://leetcode.com/problems/palindrome-number/
//
// Determine whether the ordinary decimal representation of signed 32-bit x reads the same
// forwards and backwards. The minus sign is part of the representation. There are no leading
// zeroes.

impl Solution {
    pub fn is_palindrome(mut x: i32) -> bool {
        if x < 0 {
            return false;
        }
        if x < 10 {
            return true;
        }

        let mut digits = [0u8; 10];
        let mut len = 0;
        while x > 0 {
            digits[len] = (x % 10) as u8;
            len += 1;
            x /= 10;
        }

        let mut remaining = &digits[..len];
        while let [first, middle @ .., last] = remaining {
            if first != last {
                return false;
            }
            remaining = middle;
        }

        true
    }
}

// Local tests only
include!("cases/p0009.rs");
