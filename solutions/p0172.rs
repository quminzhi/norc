// 172. Factorial Trailing Zeroes
// Idea: Fives limit the number of tens. Repeated division counts extra factors in powers of five.
// Time: O(log n). Space: O(1).

impl Solution {
    pub fn trailing_zeroes(n: i32) -> i32 {
        let mut remaining = n;
        let mut zeros = 0;
        while remaining > 0 {
            remaining /= 5;
            zeros += remaining;
        }
        zeros
    }
}
