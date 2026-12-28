// 221. Maximal Square
// Idea: At each one, extend the smallest square ending above, left or diagonally above-left.
// Keep one rolling row of side lengths.
// Time: O(rows * cols). Space: O(cols).

impl Solution {
    pub fn maximal_square(matrix: Vec<Vec<char>>) -> i32 {
        let mut dp = vec![0; matrix[0].len() + 1];
        let mut best = 0;
        for row in matrix {
            let mut diagonal = 0;
            for (j, cell) in row.into_iter().enumerate() {
                let above = dp[j + 1];
                dp[j + 1] = if cell == '1' {
                    1 + above.min(dp[j]).min(diagonal)
                } else {
                    0
                };
                diagonal = above;
                best = best.max(dp[j + 1]);
            }
        }
        best * best
    }
}
