// 209. Minimum Size Subarray Sum
// Idea: Expand a window to reach the target, then shrink it while the sum still qualifies.
// Positivity keeps both endpoints moving forward.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
        let (mut start, mut sum, mut best) = (0, 0i64, nums.len() + 1);
        for (end, &x) in nums.iter().enumerate() {
            sum += i64::from(x);
            while sum >= i64::from(target) {
                best = best.min(end + 1 - start);
                sum -= i64::from(nums[start]);
                start += 1;
            }
        }
        if best > nums.len() {
            0
        } else {
            best as i32
        }
    }
}
