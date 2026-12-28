// 73. Set Matrix Zeroes
// Idea: Store row and column flags in the matrix borders after saving whether each border needs clearing.
// Time: O(m * n). Space: O(1).

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn set_zeroes(matrix: &mut Vec<Vec<i32>>) {
        let (first, rows) = matrix.split_first_mut().unwrap();
        let clear_first_row = first.contains(&0);
        let clear_first_col = first[0] == 0 || rows.iter().any(|row| row[0] == 0);
        for row in rows.iter_mut() {
            for j in 1..row.len() {
                if row[j] == 0 {
                    row[0] = 0;
                    first[j] = 0;
                }
            }
        }
        for row in rows {
            if row[0] == 0 {
                row.fill(0);
            } else {
                for j in 1..row.len() {
                    if first[j] == 0 {
                        row[j] = 0;
                    }
                }
            }
            if clear_first_col {
                row[0] = 0;
            }
        }
        if clear_first_col {
            first[0] = 0;
        }
        if clear_first_row {
            first.fill(0);
        }
    }
}
