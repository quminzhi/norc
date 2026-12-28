// 118. Pascal's Triangle (Easy)
// https://leetcode.com/problems/pascals-triangle/
//
// Return the first num_rows rows of Pascal's triangle, starting with the single value 1. Each
// row has one more entry than its predecessor. Its two ends are 1 and every interior value
// equals the sum of its two neighbors directly above it. The row count lies between 1 and 30
// inclusive.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn generate(num_rows: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0118.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0118")]
fn first_two_rows() {
    assert_eq!(Solution::generate(1), vec![vec![1]]);
    assert_eq!(Solution::generate(2), vec![vec![1], vec![1, 1]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0118")]
fn small_triangles() {
    assert_eq!(
        Solution::generate(3),
        vec![vec![1], vec![1, 1], vec![1, 2, 1]]
    );
    assert_eq!(
        Solution::generate(5),
        vec![
            vec![1],
            vec![1, 1],
            vec![1, 2, 1],
            vec![1, 3, 3, 1],
            vec![1, 4, 6, 4, 1]
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0118")]
fn largest_triangle() {
    let rows = Solution::generate(30);
    assert_eq!(rows.len(), 30);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), i + 1);
        assert_eq!(row[0], 1);
        assert_eq!(row[i], 1);
        for j in 1..i {
            assert_eq!(row[j], rows[i - 1][j - 1] + rows[i - 1][j]);
        }
    }
}
