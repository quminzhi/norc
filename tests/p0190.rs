// 190. Reverse Bits (Easy)
// https://leetcode.com/problems/reverse-bits/
//
// Reverse the order of all 32 bits of n, including its leading zeroes, and return the
// resulting integer. Input n is an even integer between 0 and 2,147,483,646. Both input and
// result use i32.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn reverse_bits(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0190.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0190")]
fn known_bit_patterns() {
    assert_eq!(Solution::reverse_bits(43_261_596), 964_176_192);
    assert_eq!(Solution::reverse_bits(2_147_483_644), 1_073_741_822);
    assert_eq!(Solution::reverse_bits(0), 0);
    assert_eq!(Solution::reverse_bits(i32::MAX - 1), i32::MAX - 1);
    assert_eq!(Solution::reverse_bits(0x0000_fffe), 0x7fff_0000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0190")]
fn each_interior_bit_mirrors_its_position() {
    for bit in 1..31 {
        assert_eq!(
            Solution::reverse_bits(1 << bit),
            1 << (31 - bit),
            "bit {bit}"
        );
    }
}
