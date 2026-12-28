// 59. Spiral Matrix II
// Idea: Fill the outer layer clockwise and shrink the square, leaving an odd center for last.
// Time: O(n^2). Space: O(1) auxiliary.

impl Solution {
    pub fn generate_matrix(n: i32) -> Vec<Vec<i32>> {
        let n = n as usize;
        let mut matrix = vec![vec![0; n]; n];
        let mut values = 1..;
        for first in 0..n / 2 {
            let last = n - 1 - first;
            for cell in &mut matrix[first][first..last] {
                *cell = values.next().unwrap();
            }
            for row in &mut matrix[first..last] {
                row[last] = values.next().unwrap();
            }
            for cell in matrix[last][first + 1..=last].iter_mut().rev() {
                *cell = values.next().unwrap();
            }
            for row in matrix[first + 1..=last].iter_mut().rev() {
                row[first] = values.next().unwrap();
            }
        }
        if n % 2 == 1 {
            matrix[n / 2][n / 2] = (n * n) as i32;
        }
        matrix
    }
}
