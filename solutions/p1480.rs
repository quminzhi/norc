// 1480. Running Sum of 1d Array
// Idea: Add each value to a running total and overwrite it with its prefix sum.
// Time: O(n). Space: O(1) auxiliary.
// Rust focus: The loop borrows each element mutably. Returning nums then moves the whole vector.

impl Solution {
    pub fn running_sum(mut nums: Vec<i32>) -> Vec<i32> {
        let mut sum = 0;
        for value in &mut nums {
            sum += *value;
            *value = sum;
        }
        nums
    }
}
