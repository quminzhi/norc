// 153. Find Minimum in Rotated Sorted Array
// Idea: Compare the midpoint to the last candidate to identify the half containing the minimum.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        let (mut lo, mut hi) = (0, nums.len() - 1);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if nums[mid] > nums[hi] {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        nums[lo]
    }
}
