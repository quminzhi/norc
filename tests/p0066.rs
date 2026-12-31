// 66. Plus One (Easy)
// https://leetcode.com/problems/plus-one/
//
// A positive decimal integer is stored as 1 to 100 digits in most-significant-first order
// with no leading zero. Add one and return the resulting digits in the same format, allowing
// an extra digit when necessary.

impl Solution {
    pub fn plus_one(mut digits: Vec<i32>) -> Vec<i32> {
        for digit in digits.iter_mut().rev() {
            if *digit < 9 {
                *digit += 1;
                return digits;
            }
            *digit = 0;
        }

        // All digits were 9 and are now zero.
        digits.push(0);
        digits[0] = 1;
        digits
    }
}

// Local tests only
include!("cases/p0066.rs");
