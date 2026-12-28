// 190. Reverse Bits
// Idea: Append the least significant bit to the result 32 times, including leading zeroes.
// Time: O(32) = O(1). Space: O(1).

impl Solution {
    pub fn reverse_bits(n: i32) -> i32 {
        let mut bits = n as u32;
        let mut result = 0_u32;
        for _ in 0..32 {
            result = (result << 1) | (bits & 1);
            bits >>= 1;
        }
        result as i32
    }
}
