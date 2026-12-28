// 81. Search in Rotated Sorted Array II
// Idea: Search the sorted half when identifiable. If the left and middle values tie, discard the known mismatch.
// Time: O(n) worst case with duplicates, O(log n) for distinct keys. Space: O(1).

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> bool {
        let (mut lo, mut hi) = (0, nums.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if nums[mid] == target {
                return true;
            }
            if nums[mid] == nums[lo] {
                lo += 1;
                continue;
            }
            let keep_left = if nums[lo] < nums[mid] {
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
        false
    }
}
