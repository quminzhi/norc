// 308. Range Sum Query 2D - Mutable
// Idea: Maintain a 2D Fenwick tree of rectangular sums. Propagate each value delta along both
// axes. Combine four prefix queries by inclusion-exclusion.
// Time: O(mn log(m+1) log(n+1)) build, O(log(m+1) log(n+1)) per operation. Space: O(mn).

struct NumMatrix {
    values: Vec<Vec<i32>>,
    bit: Vec<Vec<i64>>,
}
impl NumMatrix {
    fn new(matrix: Vec<Vec<i32>>) -> Self {
        let (m, n) = (matrix.len(), matrix[0].len());
        let mut out = Self {
            values: vec![vec![0; n]; m],
            bit: vec![vec![0; n + 1]; m + 1],
        };
        for (i, row) in matrix.iter().enumerate() {
            for (j, &value) in row.iter().enumerate() {
                out.update(i as i32, j as i32, value);
            }
        }
        out
    }
    fn update(&mut self, row: i32, col: i32, val: i32) {
        let (r, c) = (row as usize, col as usize);
        let delta = i64::from(val) - i64::from(self.values[r][c]);
        self.values[r][c] = val;
        let mut i = r + 1;
        while i < self.bit.len() {
            let mut j = c + 1;
            while j < self.bit[i].len() {
                self.bit[i][j] += delta;
                j += j & j.wrapping_neg();
            }
            i += i & i.wrapping_neg();
        }
    }
    fn prefix(&self, mut r: usize, c: usize) -> i64 {
        let mut sum = 0;
        while r > 0 {
            let mut j = c;
            while j > 0 {
                sum += self.bit[r][j];
                j &= j - 1;
            }
            r &= r - 1;
        }
        sum
    }
    fn sum_region(&self, row1: i32, col1: i32, row2: i32, col2: i32) -> i32 {
        let (a, b, c, d) = (
            row1 as usize,
            col1 as usize,
            row2 as usize + 1,
            col2 as usize + 1,
        );
        (self.prefix(c, d) - self.prefix(a, d) - self.prefix(c, b) + self.prefix(a, b)) as i32
    }
}
