// 319. Bulb Switcher (Medium)
// https://leetcode.com/problems/bulb-switcher/
//
// All n bulbs start off. For each round r from 1 through n, toggle every bulb whose one-based
// number is divisible by r. Return the number left on after the final round. The count n is
// between 0 and one billion.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn bulb_switch(n: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0319.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0319")]
fn initial_and_small_counts() {
    assert_eq!(Solution::bulb_switch(0), 0);
    assert_eq!(Solution::bulb_switch(1), 1);
    assert_eq!(Solution::bulb_switch(2), 1);
    assert_eq!(Solution::bulb_switch(3), 1);
    assert_eq!(Solution::bulb_switch(4), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0319")]
fn perfect_square_boundaries() {
    assert_eq!(Solution::bulb_switch(15), 3);
    assert_eq!(Solution::bulb_switch(16), 4);
    assert_eq!(Solution::bulb_switch(17), 4);
    assert_eq!(Solution::bulb_switch(1000000000), 31622);
}
