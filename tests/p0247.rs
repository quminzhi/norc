// 247. Strobogrammatic Number II (Medium)
// https://leetcode.com/problems/strobogrammatic-number-ii/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// List all n-digit decimal numerals that survive a 180-degree rotation unchanged, in any
// order. Rotation swaps 6 and 9 and preserves 0, 1 and 8. Other digits are invalid. No
// leading zero is allowed except in "0". The length is between 1 and 14.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_strobogrammatic(n: i32) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0247.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0247")]
fn one_and_two_digits() {
    let mut one = Solution::find_strobogrammatic(1);
    one.sort();
    assert_eq!(one, ["0", "1", "8"]);
    let mut two = Solution::find_strobogrammatic(2);
    two.sort();
    assert_eq!(two, ["11", "69", "88", "96"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0247")]
fn larger_lengths() {
    for (n, expected) in [(3, 12), (4, 20), (5, 60), (6, 100)] {
        let mut values = Solution::find_strobogrammatic(n);
        assert_eq!(values.len(), expected);
        values.sort_unstable();
        values.dedup();
        assert_eq!(values.len(), expected);
        for word in values {
            assert_eq!(word.len(), n as usize);
            assert!(!word.starts_with('0'));
            let rotated: String = word
                .chars()
                .rev()
                .map(|ch| match ch {
                    '6' => '9',
                    '9' => '6',
                    '0' | '1' | '8' => ch,
                    _ => panic!("invalid digit"),
                })
                .collect();
            assert_eq!(word, rotated);
        }
    }
}
