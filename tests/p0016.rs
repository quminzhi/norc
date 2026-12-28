// 16. 3Sum Closest (Medium)
// https://leetcode.com/problems/3sum-closest/
//
// Choose three distinct indices whose values have a sum closest to target in absolute
// difference. Return the sum, not its distance from target. The best sum is unique. The array
// has 3 to 500 elements in -1,000..=1,000 and target lies in -10,000..=10,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn three_sum_closest(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0016.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0016")]
fn closest_and_exact() {
    assert_eq!(Solution::three_sum_closest(vec![-1, 2, 1, -4], 1), 2);
    assert_eq!(Solution::three_sum_closest(vec![0, 0, 0], 1), 0);
    assert_eq!(Solution::three_sum_closest(vec![2, -1, 3, 7], 4), 4);
    assert_eq!(Solution::three_sum_closest(vec![1, 1, 1, 0], -100), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0016")]
fn targets_outside_range() {
    assert_eq!(Solution::three_sum_closest(vec![-10, -8, -1, -2], 0), -11);
    assert_eq!(Solution::three_sum_closest(vec![5, 1, 4, 0], 100), 10);
    assert_eq!(Solution::three_sum_closest(vec![-1000, 0, 1000], 10_000), 0);
}
