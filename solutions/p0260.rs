// 260. Single Number III
// Idea: The XOR of all values keeps only the two singletons. A set bit separates them, so XOR
// within each group cancels every pair.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn single_number(nums: Vec<i32>) -> Vec<i32> {
        let xor = nums.iter().fold(0, |acc, &v| acc ^ v);
        let bit = xor & xor.wrapping_neg();
        let mut pair = vec![0, 0];
        for v in nums {
            pair[usize::from(v & bit != 0)] ^= v;
        }
        pair
    }
}
