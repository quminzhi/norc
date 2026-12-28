// 213. House Robber II
// Idea: Solve two linear ranges, each excluding one endpoint. At each house choose between
// skipping it and taking it after skipping its neighbor.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        fn linear(houses: &[i32]) -> i32 {
            let (mut prev, mut best) = (0, 0);
            for &cash in houses {
                (prev, best) = (best, best.max(prev + cash));
            }
            best
        }
        if nums.len() == 1 {
            return nums[0];
        }
        linear(&nums[..nums.len() - 1]).max(linear(&nums[1..]))
    }
}
