// 390. Elimination Game
// Idea: Survivors form an arithmetic progression. Its first term increases by the step on
// left passes and on odd-sized right passes. Double the step after each pass.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn last_remaining(n: i32) -> i32 {
        let (mut head, mut step, mut count, mut left) = (1, 1, n, true);
        while count > 1 {
            if left || count % 2 == 1 {
                head += step;
            }
            count /= 2;
            step *= 2;
            left = !left;
        }
        head
    }
}
