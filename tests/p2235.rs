// 2235. Add Two Integers (Easy)
// https://leetcode.com/problems/add-two-integers/
//
// Return the sum of two integers, each in the range -100 through 100.

#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn sum(num1: i32, num2: i32) -> i32 {
        num1 + num2
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p2235.rs");

struct Solution;

#[test]
fn example() {
    assert_eq!(Solution::sum(12, 5), 17);
}
