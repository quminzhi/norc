// 169. Majority Element (Easy)
// https://leetcode.com/problems/majority-element/
//
// Return the integer appearing strictly more than half the time in the array. The input is
// nonempty and always has such a majority. There are at most 50,000 values, each between
// -10^9 and 10^9. As a follow-up, aim for linear time and constant extra space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0169.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn strict_majority() {
    assert_eq!(Solution::majority_element(vec![3, 2, 3]), 3);
    assert_eq!(Solution::majority_element(vec![2, 2, 1, 1, 1, 2, 2]), 2);
    assert_eq!(Solution::majority_element(vec![5, 2, 3, 5, 5, 5]), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn not_necessarily_the_first_value() {
    assert_eq!(Solution::majority_element(vec![1, 3, 3]), 3);
    assert_eq!(Solution::majority_element(vec![1, 2, 0, 0, 0]), 0);
    assert_eq!(
        Solution::majority_element(vec![1000000000, -1000000000, -1000000000]),
        -1000000000
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn unanimous() {
    assert_eq!(Solution::majority_element(vec![7]), 7);
    assert_eq!(Solution::majority_element(vec![-1, -1, -1]), -1);
}
