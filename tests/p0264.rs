// 264. Ugly Number II (Medium)
// https://leetcode.com/problems/ugly-number-ii/
//
// Return the nth positive integer whose prime factors are all in {2,3,5}. The sequence begins
// with 1 and counts each value only once. The index ranges from 1 to 1690.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn nth_ugly_number(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0264.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0264")]
fn first_values() {
    assert_eq!(Solution::nth_ugly_number(1), 1);
    assert_eq!(Solution::nth_ugly_number(2), 2);
    assert_eq!(Solution::nth_ugly_number(6), 6);
    assert_eq!(Solution::nth_ugly_number(7), 8);
    assert_eq!(Solution::nth_ugly_number(10), 12);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0264")]
fn duplicates_and_upper_bound() {
    assert_eq!(Solution::nth_ugly_number(11), 15);
    assert_eq!(Solution::nth_ugly_number(15), 24);
    assert_eq!(Solution::nth_ugly_number(100), 1536);
    assert_eq!(Solution::nth_ugly_number(1690), 2123366400);
}
