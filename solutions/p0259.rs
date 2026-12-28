// 259. 3Sum Smaller
// Idea: Sort and fix the first index. When the current sum is small enough, every third index
// between the two pointers also works.
// Time: O(n^2). Space: O(1) auxiliary.

impl Solution {
    pub fn three_sum_smaller(nums: Vec<i32>, target: i32) -> i64 {
        let mut nums = nums;
        nums.sort_unstable();
        let mut count = 0i64;
        for i in 0..nums.len().saturating_sub(2) {
            let (mut left, mut right) = (i + 1, nums.len() - 1);
            while left < right {
                if nums[i] + nums[left] + nums[right] < target {
                    count += (right - left) as i64;
                    left += 1;
                } else {
                    right -= 1;
                }
            }
        }
        count
    }
}
