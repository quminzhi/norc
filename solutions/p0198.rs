// 198. House Robber
// Idea: For each house choose between skipping it and taking it with the best sum two positions back.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        let (mut earlier, mut best) = (0, 0);
        for amount in nums {
            (earlier, best) = (best, best.max(earlier + amount));
        }
        best
    }
}
