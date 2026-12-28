// 360. Sort Transformed Array (Medium)
// https://leetcode.com/problems/sort-transformed-array/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Transform each element x of a nonempty integer array sorted in ascending order (allowing
// ties) into a*x^2 + b*x + c. Return all transformed values in nondecreasing order with
// duplicates, in linear time. Coefficients and values lie in [-100,100].

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn sort_transformed_array(nums: Vec<i32>, a: i32, b: i32, c: i32) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0360.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0360")]
fn parabolas() {
    assert_eq!(
        Solution::sort_transformed_array(vec![-4, -2, 2, 4], 1, 3, 5),
        vec![3, 9, 15, 33]
    );
    assert_eq!(
        Solution::sort_transformed_array(vec![-4, -2, 2, 4], -1, 3, 5),
        vec![-23, -5, 1, 7]
    );
    assert_eq!(
        Solution::sort_transformed_array(vec![-2, 0, 2], 1, 0, 0),
        vec![0, 4, 4]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0360")]
fn linear_flat_and_singleton() {
    assert_eq!(
        Solution::sort_transformed_array(vec![-3, 1, 1, 2], 0, -2, 1),
        vec![-3, -1, -1, 7]
    );
    assert_eq!(
        Solution::sort_transformed_array(vec![1, 2, 2], 0, 0, 5),
        vec![5, 5, 5]
    );
    assert_eq!(Solution::sort_transformed_array(vec![2], 2, 1, 0), vec![10]);
}
