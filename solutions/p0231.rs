// 231. Power of Two
// Idea: Exactly one bit is set in a positive power of two. Subtracting one clears that bit
// and sets the lower bits.
// Time: O(1). Space: O(1).

impl Solution {
    pub fn is_power_of_two(n: i32) -> bool {
        n > 0 && n & (n - 1) == 0
    }
}
