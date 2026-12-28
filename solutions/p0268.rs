// 268. Missing Number
// Idea: XOR all candidates with all input values. Pairs cancel, leaving the missing value.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn missing_number(nums: Vec<i32>) -> i32 {
        let mut missing = nums.len() as i32;
        for (i, value) in nums.into_iter().enumerate() {
            missing ^= i as i32 ^ value;
        }
        missing
    }
}
