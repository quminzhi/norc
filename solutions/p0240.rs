// 240. Search a 2D Matrix II
// Idea: Start at the top right. A larger entry rules out the column, and a smaller entry
// rules out the row.
// Time: O(rows + cols). Space: O(1).

impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        let (mut row, mut width) = (0, matrix[0].len());
        while row < matrix.len() && width > 0 {
            match matrix[row][width - 1].cmp(&target) {
                std::cmp::Ordering::Less => row += 1,
                std::cmp::Ordering::Greater => width -= 1,
                std::cmp::Ordering::Equal => return true,
            }
        }
        false
    }
}
