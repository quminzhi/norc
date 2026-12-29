// 136. Single Number
// Idea: XOR cancels each identical pair, leaving only the unpaired value.
// Time: O(n). Space: O(1).
// Rust focus: into_iter moves the vector. The fold closure receives each integer by value.

impl Solution {
    pub fn single_number(nums: Vec<i32>) -> i32 {
        nums.into_iter().fold(0, |acc, value| acc ^ value)
    }
}
