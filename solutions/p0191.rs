// 191. Number of 1 Bits
// Idea: Clear the lowest set bit each time by ANDing the number with its predecessor.
// Time: O(k) for k set bits, at most 32. Space: O(1).

impl Solution {
    pub fn hamming_weight(n: i32) -> i32 {
        let mut bits = n;
        let mut count = 0;
        while bits != 0 {
            bits &= bits - 1;
            count += 1;
        }
        count
    }
}
