// 351. Android Unlock Patterns (Medium)
// https://leetcode.com/problems/android-unlock-patterns/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Use a 3 by 3 grid of dots. Count ordered paths containing from m through n different dots,
// where 1 <= m <= n <= 9. A direct segment may cross a third dot only when that dot was
// visited earlier. Count rotations and reflections separately.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn number_of_patterns(m: i32, n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0351.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0351")]
fn short_paths() {
    assert_eq!(Solution::number_of_patterns(1, 1), 9);
    assert_eq!(Solution::number_of_patterns(1, 2), 65);
    assert_eq!(Solution::number_of_patterns(2, 2), 56);
    assert_eq!(Solution::number_of_patterns(3, 3), 320);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0351")]
fn longer_paths() {
    assert_eq!(Solution::number_of_patterns(4, 4), 1624);
    assert_eq!(Solution::number_of_patterns(9, 9), 140704);
    assert_eq!(Solution::number_of_patterns(1, 9), 389497);
    assert_eq!(Solution::number_of_patterns(4, 9), 389112);
}
