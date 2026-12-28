// 326. Power of Three
// Idea: The largest power of three that fits in i32 has only powers of three as positive
// divisors.
// Time: O(1). Space: O(1).

impl Solution {
    pub fn is_power_of_three(n: i32) -> bool {
        n > 0 && 1_162_261_467 % n == 0
    }
}
