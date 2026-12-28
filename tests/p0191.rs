// 191. Number of 1 Bits (Easy)
// https://leetcode.com/problems/number-of-1-bits/
//
// Count the one bits in the binary representation of a positive integer n, at most
// 2,147,483,647. Return that count as an integer.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn hamming_weight(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0191.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0191")]
fn mixed_and_dense_patterns() {
    assert_eq!(Solution::hamming_weight(11), 3);
    assert_eq!(Solution::hamming_weight(128), 1);
    assert_eq!(Solution::hamming_weight(2_147_483_645), 30);
    assert_eq!(Solution::hamming_weight(i32::MAX), 31);
    assert_eq!(Solution::hamming_weight(0x5555_5555), 16);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0191")]
fn single_bits_and_low_runs() {
    for bit in 0..31 {
        assert_eq!(Solution::hamming_weight(1 << bit), 1);
        let low_ones = i32::MAX >> (30 - bit);
        assert_eq!(Solution::hamming_weight(low_ones), bit + 1);
    }
}
