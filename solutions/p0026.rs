// 26. Remove Duplicates from Sorted Array
// Idea: Keep one representative of each sorted run at a growing write position.
// Time: O(n). Space: O(1).
// Rust focus: Indexing copies an i32, so the read can finish before the write to the same slice.

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        let mut written = 0;
        for read in 0..nums.len() {
            if written == 0 || nums[written - 1] != nums[read] {
                nums[written] = nums[read];
                written += 1;
            }
        }
        written as i32
    }
}
