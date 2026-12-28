// 53. Maximum Subarray
// Idea: Extend the best segment ending at the previous index or start a fresh segment here.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        let mut ending = nums[0];
        let mut best = ending;
        for &value in &nums[1..] {
            ending = value + ending.max(0);
            best = best.max(ending);
        }
        best
    }
}
