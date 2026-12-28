// 48. Rotate Image
// Idea: Reverse the row order and transpose in place, mapping each cell to its clockwise position.
// Time: O(n^2). Space: O(1).

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn rotate(matrix: &mut Vec<Vec<i32>>) {
        matrix.reverse();
        for i in 1..matrix.len() {
            let (above, rest) = matrix.split_at_mut(i);
            for (j, row) in above.iter_mut().enumerate() {
                std::mem::swap(&mut row[i], &mut rest[0][j]);
            }
        }
    }
}
