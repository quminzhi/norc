// 2235. Add Two Integers (Easy)
// https://leetcode.com/problems/add-two-integers/
//
// Return the sum of two integers, each in the range -100 through 100.

impl Solution {
    pub fn sum(num1: i32, num2: i32) -> i32 {
        num1 + num2
    }
}

// Local tests only
include!("cases/p2235.rs");
