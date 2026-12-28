// 29. Divide Two Integers
// Idea: Set quotient bits high to low, checking a shifted remainder before shifting the divisor.
// Time: O(32). Space: O(1).

impl Solution {
    pub fn divide(dividend: i32, divisor: i32) -> i32 {
        if dividend == i32::MIN && divisor == -1 {
            return i32::MAX;
        }
        let mut rest = dividend.unsigned_abs();
        let step = divisor.unsigned_abs();
        let mut quotient = 0_u32;
        for shift in (0..32).rev() {
            if (rest >> shift) >= step {
                rest -= step << shift;
                quotient |= 1 << shift;
            }
        }
        if (dividend < 0) != (divisor < 0) {
            quotient.wrapping_neg() as i32
        } else {
            quotient as i32
        }
    }
}
