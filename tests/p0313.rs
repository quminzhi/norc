// 313. Super Ugly Number (Medium)
// https://leetcode.com/problems/super-ugly-number/
//
// Given n and a nonempty sorted list of distinct primes, return the nth positive integer
// whose prime factors all come from the list. Count 1 as the first integer and count each
// value once. The result fits i32.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn nth_super_ugly_number(n: i32, primes: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0313.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0313")]
fn several_primes() {
    assert_eq!(Solution::nth_super_ugly_number(12, vec![2, 7, 13, 19]), 32);
    assert_eq!(Solution::nth_super_ugly_number(10, vec![2, 3, 5]), 12);
    assert_eq!(Solution::nth_super_ugly_number(6, vec![2, 3]), 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0313")]
fn single_and_large_primes() {
    assert_eq!(Solution::nth_super_ugly_number(1, vec![2, 3, 5]), 1);
    assert_eq!(Solution::nth_super_ugly_number(5, vec![3]), 81);
    assert_eq!(Solution::nth_super_ugly_number(3, vec![991]), 982081);
    assert_eq!(Solution::nth_super_ugly_number(31, vec![2]), 1073741824);
}
