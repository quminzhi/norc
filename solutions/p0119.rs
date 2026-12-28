// 119. Pascal's Triangle II
// Idea: Use consecutive binomial coefficients, widening the intermediate product to i64.
// Time: O(r) for row r. Space: O(1) beyond the output.

impl Solution {
    pub fn get_row(row_index: i32) -> Vec<i32> {
        let mut row = vec![1];
        let n = i64::from(row_index);
        let mut coefficient = 1_i64;
        for k in 1..=n {
            coefficient = coefficient * (n - k + 1) / k;
            row.push(coefficient as i32);
        }
        row
    }
}
