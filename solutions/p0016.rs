// 16. 3Sum Closest
// Idea: Fix one sorted value and move two pointers toward the target, tracking the nearest sum.
// Time: O(n^2). Space: O(log n) for sorting.

impl Solution {
    pub fn three_sum_closest(mut nums: Vec<i32>, target: i32) -> i32 {
        nums.sort_unstable();
        let mut best = nums[0] + nums[1] + nums[2];
        for i in 0..nums.len() - 2 {
            let (mut l, mut r) = (i + 1, nums.len() - 1);
            while l < r {
                let sum = nums[i] + nums[l] + nums[r];
                if sum.abs_diff(target) < best.abs_diff(target) {
                    best = sum;
                }
                match sum.cmp(&target) {
                    std::cmp::Ordering::Less => l += 1,
                    std::cmp::Ordering::Greater => r -= 1,
                    std::cmp::Ordering::Equal => return target,
                }
            }
        }
        best
    }
}
