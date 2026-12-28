// 376. Wiggle Subsequence
// Idea: Maintain the best lengths ending in an up or down step. A rise extends a down ending,
// and a fall extends an up ending. Plateaus change neither.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn wiggle_max_length(nums: Vec<i32>) -> i32 {
        let (mut up, mut down) = (1, 1);
        for pair in nums.windows(2) {
            if pair[0] < pair[1] {
                up = down + 1;
            } else if pair[0] > pair[1] {
                down = up + 1;
            }
        }
        up.max(down)
    }
}
