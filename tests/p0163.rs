// 163. Missing Ranges (Easy)
// https://leetcode.com/problems/missing-ranges/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// An inclusive integer interval [lower, upper] contains a sorted array of distinct numbers.
// Return the shortest list of disjoint inclusive intervals covering exactly the numbers that
// are absent from the array. Sort the intervals by starting point and represent an isolated
// missing value x as [x, x]. There are at most 100 input numbers. The bounds satisfy -10^9 <=
// lower <= upper <= 10^9.

#[allow(unused_variables)]
impl Solution {
    pub fn find_missing_ranges(nums: Vec<i32>, lower: i32, upper: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
include!("cases/p0163.rs");
