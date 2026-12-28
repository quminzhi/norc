// 35. Search Insert Position
// Idea: Binary search the boundary after all elements strictly less than the target.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        nums.partition_point(|&x| x < target) as i32
    }
}
