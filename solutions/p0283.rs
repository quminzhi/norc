// 283. Move Zeroes
// Idea: Maintain the next free slot after the stable nonzero prefix. Swap each nonzero value
// into that slot.
// Time: O(n). Space: O(1).
// Rust focus: The slice method swap takes one mutable borrow and permits equal indices.

#[allow(clippy::ptr_arg)]
impl Solution {
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut write = 0;
        for read in 0..nums.len() {
            if nums[read] != 0 {
                nums.swap(write, read);
                write += 1;
            }
        }
    }
}
