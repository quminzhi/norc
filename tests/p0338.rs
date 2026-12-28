// 338. Counting Bits (Easy)
// https://leetcode.com/problems/counting-bits/
//
// For every integer i in the inclusive range 0..=n, count the one bits in its binary
// representation. Return these counts in index order. The upper bound n is between 0 and
// 100,000. Aim for linear time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn count_bits(n: i32) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0338.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0338")]
fn small_bounds() {
    assert_eq!(Solution::count_bits(0), vec![0]);
    assert_eq!(Solution::count_bits(1), vec![0, 1]);
    assert_eq!(Solution::count_bits(2), vec![0, 1, 1]);
    assert_eq!(Solution::count_bits(5), vec![0, 1, 1, 2, 1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0338")]
fn bit_boundaries() {
    assert_eq!(Solution::count_bits(8), vec![0, 1, 1, 2, 1, 2, 2, 3, 1]);
    assert_eq!(
        Solution::count_bits(10),
        vec![0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2]
    );
}
