// 200. Number of Islands (Medium)
// https://leetcode.com/problems/number-of-islands/
//
// Count the islands in a rectangular grid of 1 to 300 rows and 1 to 300 columns. The
// character '1' represents land and '0' represents water. An island is a maximal group of
// land cells linked by moves up, down, left or right. Diagonals do not connect cells. The
// area beyond the grid is water.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0200.rs");

struct Solution;

fn check(rows: &[&str], expected: i32) {
    let grid = rows.iter().map(|s| s.chars().collect()).collect();
    assert_eq!(Solution::num_islands(grid), expected, "grid {rows:?}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0200")]
fn components_and_narrow_bridges() {
    check(&["11110", "11010", "11000", "00000"], 1);
    check(&["11000", "11000", "00100", "00011"], 3);
    check(&["10101", "11111", "10101"], 1);
    check(&["11111", "10001", "10101", "10001", "11111"], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0200")]
fn diagonals_and_single_dimensions() {
    check(&["1"], 1);
    check(&["0"], 0);
    check(&["000", "000"], 0);
    check(&["101", "010", "101"], 5);
    check(&["101101"], 3);
    check(&["1", "0", "0", "1", "1"], 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0200")]
fn largest_checkerboard() {
    let grid = (0..300)
        .map(|row| {
            (0..300)
                .map(|col| if (row + col) % 2 == 0 { '1' } else { '0' })
                .collect()
        })
        .collect();
    assert_eq!(Solution::num_islands(grid), 45_000);
}
