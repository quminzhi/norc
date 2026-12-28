// 279. Perfect Squares (Medium)
// https://leetcode.com/problems/perfect-squares/
//
// Write n as a sum of the fewest positive perfect squares and return the required number of
// terms. Each square can be reused. The input ranges from 1 to 10,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn num_squares(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0279.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0279")]
fn squares_and_repetitions() {
    assert_eq!(Solution::num_squares(1), 1);
    assert_eq!(Solution::num_squares(4), 1);
    assert_eq!(Solution::num_squares(12), 3);
    assert_eq!(Solution::num_squares(13), 2);
    assert_eq!(Solution::num_squares(10000), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0279")]
fn up_to_four_terms() {
    assert_eq!(Solution::num_squares(2), 2);
    assert_eq!(Solution::num_squares(3), 3);
    assert_eq!(Solution::num_squares(7), 4);
    assert_eq!(Solution::num_squares(23), 4);
    assert_eq!(Solution::num_squares(28), 4);
}
