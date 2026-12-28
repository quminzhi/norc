// 280. Wiggle Sort
// Idea: Check adjacent pairs from left to right. Swapping a violating pair makes the shared
// element even more suitable for the previous comparison.
// Time: O(n). Space: O(1).

#[allow(clippy::ptr_arg)]
impl Solution {
    pub fn wiggle_sort(nums: &mut Vec<i32>) {
        for i in 1..nums.len() {
            let wrong = if i % 2 == 1 {
                nums[i] < nums[i - 1]
            } else {
                nums[i] > nums[i - 1]
            };
            if wrong {
                nums.swap(i - 1, i);
            }
        }
    }
}
