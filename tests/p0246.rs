// 246. Strobogrammatic Number (Easy)
// https://leetcode.com/problems/strobogrammatic-number/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Does the nonempty decimal numeral num look unchanged after a 180-degree rotation? A
// rotation exchanges 6 with 9, preserves 0, 1 and 8, and invalidates every other digit. No
// leading zero occurs except in "0".

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_strobogrammatic(num: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0246.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0246")]
fn rotational_symmetry() {
    assert!(Solution::is_strobogrammatic("0".to_owned()));
    assert!(Solution::is_strobogrammatic("69".to_owned()));
    assert!(Solution::is_strobogrammatic("88".to_owned()));
    assert!(Solution::is_strobogrammatic("101".to_owned()));
    assert!(Solution::is_strobogrammatic("619".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0246")]
fn invalid_or_mismatched() {
    assert!(!Solution::is_strobogrammatic("2".to_owned()));
    assert!(!Solution::is_strobogrammatic("962".to_owned()));
    assert!(!Solution::is_strobogrammatic("6".to_owned()));
    assert!(!Solution::is_strobogrammatic("66".to_owned()));
    assert!(!Solution::is_strobogrammatic("10".to_owned()));
    assert!(!Solution::is_strobogrammatic("8189".to_owned()));
}
