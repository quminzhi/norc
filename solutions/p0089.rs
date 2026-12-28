// 89. Gray Code
// Idea: XOR each index with its right shift so adjacent codes differ by one bit, including the wraparound.
// Time: O(2^n). Space: O(1) auxiliary.

impl Solution {
    pub fn gray_code(n: i32) -> Vec<i32> {
        (0..1 << n).map(|i| i ^ (i >> 1)).collect()
    }
}
