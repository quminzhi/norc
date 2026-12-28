// 198. House Robber (Medium)
// https://leetcode.com/problems/house-robber/
//
// Choose houses on a straight street to maximize the total cash collected. No two chosen
// houses may be adjacent. The first and last houses are not neighbors unless they are
// consecutive in the array. Return the maximum total, not the chosen indices. There are 1 to
// 100 houses and each holds between 0 and 400 units.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn rob(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0198.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0198")]
fn not_always_every_other_house() {
    assert_eq!(Solution::rob(vec![1, 2, 3, 1]), 4);
    assert_eq!(Solution::rob(vec![2, 7, 9, 3, 1]), 12);
    assert_eq!(Solution::rob(vec![2, 1, 1, 2]), 4);
    assert_eq!(Solution::rob(vec![4, 7, 4]), 8);
    assert_eq!(Solution::rob(vec![5, 1, 1, 5, 1, 1, 5]), 15);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0198")]
fn small_and_maximum_streets() {
    assert_eq!(Solution::rob(vec![0]), 0);
    assert_eq!(Solution::rob(vec![100]), 100);
    assert_eq!(Solution::rob(vec![9, 1]), 9);
    assert_eq!(Solution::rob(vec![0; 100]), 0);
    assert_eq!(Solution::rob(vec![400; 100]), 20_000);
}
