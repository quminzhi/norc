// 304. Range Sum Query 2D - Immutable
// Idea: Store sums of top-left rectangles with a zero border. Combine four prefix sums by
// inclusion-exclusion.
// Time: O(mn) build, O(1) per query. Space: O(mn).

struct NumMatrix {
    prefix: Vec<Vec<i64>>,
}
impl NumMatrix {
    fn new(matrix: Vec<Vec<i32>>) -> Self {
        let mut prefix = vec![vec![0; matrix[0].len() + 1]; matrix.len() + 1];
        for (i, row) in matrix.iter().enumerate() {
            let mut running = 0;
            for (j, &val) in row.iter().enumerate() {
                running += i64::from(val);
                prefix[i + 1][j + 1] = prefix[i][j + 1] + running;
            }
        }
        Self { prefix }
    }
    fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        let (a, b, c, d) = (
            row1 as usize,
            col1 as usize,
            row2 as usize + 1,
            col2 as usize + 1,
        );
        let p = &self.prefix;
        (p[c][d] - p[a][d] - p[c][b] + p[a][b]) as i32
    }
}
