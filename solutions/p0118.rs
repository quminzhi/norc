// 118. Pascal's Triangle
// Idea: Keep both edges equal to one and sum adjacent entries from the previous row.
// Time: O(r^2) for r rows. Space: O(1) beyond the output.

impl Solution {
    pub fn generate(num_rows: i32) -> Vec<Vec<i32>> {
        let mut rows: Vec<Vec<i32>> = Vec::new();
        for i in 0..num_rows as usize {
            let mut row = vec![1; i + 1];
            if let Some(prev) = rows.last() {
                for (pair, dest) in prev.windows(2).zip(&mut row[1..]) {
                    *dest = pair[0] + pair[1];
                }
            }
            rows.push(row);
        }
        rows
    }
}
