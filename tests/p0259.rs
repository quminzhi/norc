// 259. 3Sum Smaller (Medium)
// https://leetcode.com/problems/3sum-smaller/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Count index triples i < j < k for which nums[i] + nums[j] + nums[k] is strictly less than
// target. Different positions count separately even for equal values. The length is at most
// 3,500, and values and target range from -100 to 100. Use i64 because the count can exceed
// i32.

#[allow(unused_variables)]
impl Solution {
    pub fn three_sum_smaller(nums: Vec<i32>, target: i32) -> i64 {
        todo!()
    }
}

// Local tests only
include!("cases/p0259.rs");
