// 258. Add Digits
// Idea: Digit sums preserve the remainder modulo 9. Use the representative in 1 through 9 for
// positive values and handle zero separately.
// Time: O(1). Space: O(1).

impl Solution {
    pub fn add_digits(num: i32) -> i32 {
        if num == 0 {
            0
        } else {
            1 + (num - 1) % 9
        }
    }
}
