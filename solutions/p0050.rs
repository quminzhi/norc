// 50. Pow(x, n)
// Idea: Read the unsigned exponent one bit at a time, squaring the base and multiplying selected powers.
// Time: O(log(1 + |n|)). Space: O(1).

impl Solution {
    pub fn my_pow(mut x: f64, n: i32) -> f64 {
        if n < 0 {
            x = x.recip();
        }
        let mut exponent = n.unsigned_abs();
        let mut result = 1.0;
        while exponent > 0 {
            if exponent & 1 != 0 {
                result *= x;
            }
            x *= x;
            exponent >>= 1;
        }
        result
    }
}
