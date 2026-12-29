// 27. Remove Element
// Idea: Compact the elements that differ from val, writing each at the next free slot.
// Time: O(n). Space: O(1).
// Rust focus: The returned length describes a prefix. A slice borrow suffices to overwrite it.

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {
        let mut written = 0;
        for read in 0..nums.len() {
            if nums[read] != val {
                nums[written] = nums[read];
                written += 1;
            }
        }
        written as i32
    }
}
