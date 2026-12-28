// 189. Rotate Array
// Idea: Reverse the array, then reverse the two blocks separated by the normalized shift.
// Time: O(n). Space: O(1).

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn rotate(nums: &mut Vec<i32>, k: i32) {
        let shift = k as usize % nums.len();
        nums.reverse();
        nums[..shift].reverse();
        nums[shift..].reverse();
    }
}
