// 360. Sort Transformed Array
// Idea: For a convex parabola the largest remaining value is at an endpoint, for a concave
// one the smallest. Fill from the appropriate end.
// Time: O(n). Space: O(1) beyond output.

impl Solution {
    pub fn sort_transformed_array(nums: Vec<i32>, a: i32, b: i32, c: i32) -> Vec<i32> {
        let f = |x: i32| a * x * x + b * x + c;
        let (mut left, mut right) = (0, nums.len());
        let mut out = vec![0; nums.len()];
        for i in 0..nums.len() {
            let (lo, hi) = (f(nums[left]), f(nums[right - 1]));
            let index = if a >= 0 { nums.len() - 1 - i } else { i };
            out[index] = if (lo >= hi) == (a >= 0) {
                left += 1;
                lo
            } else {
                right -= 1;
                hi
            };
        }
        out
    }
}
