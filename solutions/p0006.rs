// 6. Zigzag Conversion
// Idea: Fold each down-and-up cycle onto the row indices, then concatenate the rows.
// Time: O(n). Space: O(n).

impl Solution {
    pub fn convert(s: String, num_rows: i32) -> String {
        let rows = num_rows as usize;
        if rows == 1 || rows >= s.len() {
            return s;
        }
        let cycle = 2 * (rows - 1);
        let mut lines = vec![String::new(); rows];
        for (i, ch) in s.chars().enumerate() {
            let pos = i % cycle;
            lines[pos.min(cycle - pos)].push(ch);
        }
        lines.concat()
    }
}
