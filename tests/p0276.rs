// 276. Paint Fence (Medium)
// https://leetcode.com/problems/paint-fence/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Paint n posts in a line using k labeled colors, with no three consecutive posts sharing a
// color. Count the valid color sequences. Both parameters are positive and the count fits a
// signed 32-bit integer.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn num_ways(n: i32, k: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0276.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0276")]
fn short_fences() {
    assert_eq!(Solution::num_ways(1, 1), 1);
    assert_eq!(Solution::num_ways(1, 7), 7);
    assert_eq!(Solution::num_ways(2, 3), 9);
    assert_eq!(Solution::num_ways(3, 2), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0276")]
fn run_limit() {
    assert_eq!(Solution::num_ways(3, 1), 0);
    assert_eq!(Solution::num_ways(7, 1), 0);
    assert_eq!(Solution::num_ways(4, 2), 10);
    assert_eq!(Solution::num_ways(5, 3), 180);
}
