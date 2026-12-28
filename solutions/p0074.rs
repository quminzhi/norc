// 74. Search a 2D Matrix
// Idea: Treat row-major positions as one sorted array and translate only the midpoint to coordinates.
// Time: O(log(m * n)). Space: O(1).

impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        let width = matrix[0].len();
        let (mut lo, mut hi) = (0, matrix.len() * width);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match matrix[mid / width][mid % width].cmp(&target) {
                std::cmp::Ordering::Equal => return true,
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
            }
        }
        false
    }
}
