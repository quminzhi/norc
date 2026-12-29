// 1. Two Sum (Easy)
// https://leetcode.com/problems/two-sum/
//
// Return two distinct zero-based indices whose values add up to target. The array contains 2
// to 10,000 integers. Values and target lie in -10^9..=10^9. Exactly one pair of indices
// works, and either order is valid. Equal numbers may occupy different positions.

use std::collections::HashMap;

#[allow(unused_variables)]
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut memo: HashMap<i32, i32> = HashMap::new();
        for (i, &num) in nums.iter().enumerate() {
            let buddy = target - num;
            if let Some(&j) = memo.get(&buddy) {
                return vec![j, i as i32];
            }
            memo.insert(num, i as i32);
        }
        vec![]
    }
}

// Local tests only
include!("cases/p0001.rs");
