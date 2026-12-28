// 80. Remove Duplicates from Sorted Array II
// Idea: A sorted value can be kept exactly when it differs from the value two kept positions back.
// Time: O(n). Space: O(1).

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        let mut written = 0;
        for read in 0..nums.len() {
            if written < 2 || nums[written - 2] != nums[read] {
                nums[written] = nums[read];
                written += 1;
            }
        }
        written as i32
    }
}
