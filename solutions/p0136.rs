// 136. Single Number
// Idea: XOR cancels each identical pair, leaving only the unpaired value.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn single_number(nums: Vec<i32>) -> i32 {
        nums.into_iter().fold(0, |acc, value| acc ^ value)
    }
}
