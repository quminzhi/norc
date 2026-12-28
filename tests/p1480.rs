// 1480. Running Sum of 1d Array (Easy)
// https://leetcode.com/problems/running-sum-of-1d-array/
//
// Return the inclusive prefix sums of a nonempty integer array. Each sum fits in i32.

#[cfg(not(feature = "reference"))]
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

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p1480.rs");

struct Solution;

#[test]
fn example() {
    assert_eq!(Solution::running_sum(vec![1, 2, 3, 4]), vec![1, 3, 6, 10]);
}

#[test]
fn single_element() {
    assert_eq!(Solution::running_sum(vec![-3]), vec![-3]);
}
