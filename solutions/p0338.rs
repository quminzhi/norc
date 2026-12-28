// 338. Counting Bits
// Idea: Dropping the last bit leaves an already counted integer. Add the dropped bit to its
// count.
// Time: O(n). Space: O(1) excluding the result.

impl Solution {
    pub fn count_bits(n: i32) -> Vec<i32> {
        let mut counts = vec![0; n as usize + 1];
        for i in 1..counts.len() {
            counts[i] = counts[i >> 1] + (i & 1) as i32;
        }
        counts
    }
}
