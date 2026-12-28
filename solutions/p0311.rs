// 311. Sparse Matrix Multiplication
// Idea: Index the nonzeros of each row of mat2. For every nonzero mat1[i][k], accumulate only
// the nonzeros in row k of mat2.
// Time: O(mk + kn + mn + z) for z nonzero multiplication pairs. Space: O(k + nnz(mat2))
// excluding output.

impl Solution {
    pub fn multiply(mat1: Vec<Vec<i32>>, mat2: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut result = vec![vec![0; mat2[0].len()]; mat1.len()];
        let right: Vec<Vec<_>> = mat2
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .enumerate()
                    .filter(|&(_, v)| v != 0)
                    .collect()
            })
            .collect();
        for (i, row) in mat1.iter().enumerate() {
            for (k, &a) in row.iter().enumerate() {
                if a != 0 {
                    for &(j, b) in &right[k] {
                        result[i][j] += a * b;
                    }
                }
            }
        }
        result
    }
}
