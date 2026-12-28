// 343. Integer Break (Medium)
// https://leetcode.com/problems/integer-break/
//
// Split the integer n (2 through 58) into at least two positive integers summing to n. Return
// the largest possible product of the parts.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn integer_break(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0343.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0343")]
fn mandatory_split() {
    assert_eq!(Solution::integer_break(2), 1);
    assert_eq!(Solution::integer_break(3), 2);
    assert_eq!(Solution::integer_break(4), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0343")]
fn remainders_and_largest_input() {
    assert_eq!(Solution::integer_break(5), 6);
    assert_eq!(Solution::integer_break(8), 18);
    assert_eq!(Solution::integer_break(10), 36);
    assert_eq!(Solution::integer_break(58), 1549681956);
}
