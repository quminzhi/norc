// 357. Count Numbers with Unique Digits
// Idea: Count zero separately. For each positive length there are nine leading choices and
// one fewer remaining digit at each step.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn count_numbers_with_unique_digits(n: i32) -> i32 {
        let mut result = 1;
        let mut ways = 9;
        for len in 1..=n {
            result += ways;
            ways *= 10 - len;
        }
        result
    }
}
