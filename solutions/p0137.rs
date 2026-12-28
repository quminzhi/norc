// 137. Single Number II
// Idea: Two bit masks track counts modulo three. A third occurrence clears both masks.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn single_number(nums: Vec<i32>) -> i32 {
        let (mut once, mut twice) = (0, 0);
        for value in nums {
            once = (once ^ value) & !twice;
            twice = (twice ^ value) & !once;
        }
        once
    }
}
