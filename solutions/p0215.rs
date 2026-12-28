// 215. Kth Largest Element in an Array
// Idea: Select index n - k in ascending order. Partitioning places the target element
// correctly without sorting either side.
// Time: O(n). Space: O(1) auxiliary.

impl Solution {
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        let mut nums = nums;
        let index = nums.len() - k as usize;
        *nums.select_nth_unstable(index).1
    }
}
