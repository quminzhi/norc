// 33. Search in Rotated Sorted Array
// Idea: One half is sorted at each midpoint. Check its endpoints to discard the half without the target.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let (mut lo, mut hi) = (0, nums.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if nums[mid] == target {
                return mid as i32;
            }
            let keep_left = if nums[lo] <= nums[mid] {
                (nums[lo]..nums[mid]).contains(&target)
            } else {
                !(nums[mid]..=nums[hi - 1]).contains(&target)
            };
            if keep_left {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        -1
    }
}
