// 342. Power of Four
// Idea: A positive power of two is a power of four precisely when its only set bit has an
// even index.
// Time: O(1). Space: O(1).

impl Solution {
    pub fn is_power_of_four(n: i32) -> bool {
        n > 0 && n & (n - 1) == 0 && n.trailing_zeros() & 1 == 0
    }
}
