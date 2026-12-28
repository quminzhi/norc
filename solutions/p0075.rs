// 75. Sort Colors
// Idea: Shrink the unknown region by sending zeroes left and twos right, rechecking incoming right-side values.
// Time: O(n). Space: O(1).

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn sort_colors(nums: &mut Vec<i32>) {
        let (mut left, mut i, mut right) = (0, 0, nums.len());
        while i < right {
            match nums[i] {
                0 => {
                    nums.swap(i, left);
                    left += 1;
                    i += 1;
                }
                1 => i += 1,
                2 => {
                    right -= 1;
                    nums.swap(i, right);
                }
                _ => unreachable!(),
            }
        }
    }
}
