// 45. Jump Game II
// Idea: Scan each jump's reachable interval and use its farthest reach as the next boundary.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn jump(nums: Vec<i32>) -> i32 {
        let (mut jumps, mut boundary, mut farthest) = (0, 0, 0);
        for (i, &step) in nums[..nums.len() - 1].iter().enumerate() {
            farthest = farthest.max(i + step as usize);
            if i == boundary {
                jumps += 1;
                boundary = farthest;
            }
        }
        jumps
    }
}
