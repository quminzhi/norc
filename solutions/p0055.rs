// 55. Jump Game
// Idea: Track the farthest reachable index. A gap before the next position cannot be crossed.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {
        let mut farthest = 0;
        for (i, &jump) in nums.iter().enumerate() {
            if i > farthest {
                return false;
            }
            farthest = farthest.max(i + jump as usize);
        }
        true
    }
}
