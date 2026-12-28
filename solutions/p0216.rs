// 216. Combination Sum III
// Idea: Enumerate subsets of the nine digits. Filter by size, then check the sum of each
// selected set.
// Time: O(9 * 2^9). Space: O(9) beyond output.

impl Solution {
    pub fn combination_sum3(k: i32, n: i32) -> Vec<Vec<i32>> {
        let mut answers = Vec::new();
        for mask in 1u32..1 << 9 {
            if mask.count_ones() != k as u32 {
                continue;
            }
            let digits: Vec<i32> = (1..=9).filter(|&d| mask & (1 << (d - 1)) != 0).collect();
            if digits.iter().sum::<i32>() == n {
                answers.push(digits);
            }
        }
        answers
    }
}
