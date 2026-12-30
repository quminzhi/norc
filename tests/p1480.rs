// 1480. Running Sum of 1d Array (Easy)
// https://leetcode.com/problems/running-sum-of-1d-array/
//
// Return the inclusive prefix sums of a nonempty integer array. Each sum fits in i32.

impl Solution {
    pub fn running_sum(mut nums: Vec<i32>) -> Vec<i32> {
        let mut sum = 0;
        for value in &mut nums {
            sum += *value;
            *value = sum;
        }

        // // three usages
        // // 1.
        // for value in &mut nums {
        //     // ...
        // }
        // // 2.
        // for value in nums.iter_mut() {
        //     // ...
        // }
        // // 3.
        // for (i, value) in nums.iter_mut().enumerate() {
        //     // ...
        // }

        nums
    }
}

// Local tests only
include!("cases/p1480.rs");
