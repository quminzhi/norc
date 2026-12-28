// 36. Valid Sudoku
// Idea: Track used digits with a bit mask for each row, column and box. Reject a repeated bit.
// Time: O(81). Space: O(1).

impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        let mut rows = [0_u16; 9];
        let mut columns = [0_u16; 9];
        let mut boxes = [0_u16; 9];
        for (r, row) in board.iter().enumerate() {
            for (c, &ch) in row.iter().enumerate() {
                if ch == '.' {
                    continue;
                }
                let bit = 1 << (ch as u8 - b'1');
                let block = r / 3 * 3 + c / 3;
                if (rows[r] | columns[c] | boxes[block]) & bit != 0 {
                    return false;
                }
                rows[r] |= bit;
                columns[c] |= bit;
                boxes[block] |= bit;
            }
        }
        true
    }
}
