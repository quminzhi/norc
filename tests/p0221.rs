// 221. Maximal Square (Medium)
// https://leetcode.com/problems/maximal-square/
//
// Find the largest axis-aligned square consisting only of '1' cells in a rectangular binary
// character matrix. Return its area, or 0 if no such square exists. Both dimensions are
// between 1 and 300.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn maximal_square(matrix: Vec<Vec<char>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0221.rs");

struct Solution;

fn check(rows: Vec<String>, expected: i32) {
    let matrix = rows.iter().map(|s| s.chars().collect()).collect();
    assert_eq!(Solution::maximal_square(matrix), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0221")]
fn area_not_side_length() {
    check(
        vec![
            "10100".to_owned(),
            "10111".to_owned(),
            "11111".to_owned(),
            "10010".to_owned(),
        ],
        4,
    );
    check(
        vec!["1111".to_owned(), "1111".to_owned(), "1111".to_owned()],
        9,
    );
    check(
        vec!["111".to_owned(), "101".to_owned(), "111".to_owned()],
        1,
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0221")]
fn thin_or_zero_matrix() {
    check(vec!["0".to_owned()], 0);
    check(vec!["00100".to_owned()], 1);
    check(vec!["1".to_owned(), "1".to_owned(), "1".to_owned()], 1);
    check(vec!["00".to_owned(), "00".to_owned()], 0);
}
