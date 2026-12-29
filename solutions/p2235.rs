// 2235. Add Two Integers
// Idea: The input bounds allow direct addition in i32.
// Time: O(1). Space: O(1).
// Rust focus: A final expression without a semicolon supplies the return value.

impl Solution {
    pub fn sum(num1: i32, num2: i32) -> i32 {
        num1 + num2
    }
}
