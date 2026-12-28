// 396. Rotate Function
// Idea: Moving the final element to the front adds the total array sum and subtracts n times
// the moved value. Update from the original rotation using i64 intermediates.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn max_rotate_function(nums: Vec<i32>) -> i32 {
        let total: i64 = nums.iter().map(|&x| i64::from(x)).sum();
        let mut score: i64 = nums
            .iter()
            .enumerate()
            .map(|(i, &x)| i as i64 * i64::from(x))
            .sum();
        let mut best = score;
        for &x in nums.iter().rev().take(nums.len() - 1) {
            score += total - nums.len() as i64 * i64::from(x);
            best = best.max(score);
        }
        best as i32
    }
}
