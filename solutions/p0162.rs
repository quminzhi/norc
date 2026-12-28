// 162. Find Peak Element
// Idea: A rising middle edge guarantees a peak on the right. Otherwise retain the midpoint and left half.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn find_peak_element(nums: Vec<i32>) -> i32 {
        let (mut lo, mut hi) = (0, nums.len() - 1);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if nums[mid] < nums[mid + 1] {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo as i32
    }
}
