// 356. Line Reflection (Medium)
// https://leetcode.com/problems/line-reflection/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Given nonempty 2D integer points [x, y], decide if some vertical line reflects the point
// set onto itself. The line may have a half-integer x coordinate. Treat repeated points as
// one point and leave y unchanged.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_reflected(points: Vec<Vec<i32>>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0356.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0356")]
fn integer_and_half_integer_axes() {
    assert!(Solution::is_reflected(vec![vec![1, 1], vec![-1, 1]]));
    assert!(Solution::is_reflected(vec![
        vec![1, 2],
        vec![4, 2],
        vec![2, 3],
        vec![3, 3]
    ]));
    assert!(Solution::is_reflected(vec![vec![0, 1], vec![0, 2]]));
    assert!(Solution::is_reflected(vec![
        vec![1, 0],
        vec![1, 0],
        vec![3, 0]
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0356")]
fn check_both_coordinates() {
    assert!(!Solution::is_reflected(vec![vec![1, 1], vec![-1, -1]]));
    assert!(!Solution::is_reflected(vec![
        vec![0, 1],
        vec![4, 1],
        vec![1, 1]
    ]));
    assert!(!Solution::is_reflected(vec![
        vec![1, 3],
        vec![2, 4],
        vec![4, 3]
    ]));
}
