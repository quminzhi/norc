// 287. Find the Duplicate Number (Medium)
// https://leetcode.com/problems/find-the-duplicate-number/
//
// Among n+1 integers in 1..=n, exactly one distinct value occurs more than once. Return that
// value, which may occur more than twice. Do not modify the input. Use constant extra space.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_duplicate(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0287.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0287")]
fn duplicated_twice() {
    assert_eq!(Solution::find_duplicate(vec![1, 3, 4, 2, 2]), 2);
    assert_eq!(Solution::find_duplicate(vec![3, 1, 3, 4, 2]), 3);
    assert_eq!(Solution::find_duplicate(vec![1, 1]), 1);
    assert_eq!(Solution::find_duplicate(vec![4, 3, 2, 1, 4]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0287")]
fn repeated_more_than_twice() {
    assert_eq!(Solution::find_duplicate(vec![3, 3, 3, 3, 3]), 3);
    assert_eq!(Solution::find_duplicate(vec![2, 4, 2, 2, 1]), 2);
    assert_eq!(Solution::find_duplicate(vec![1, 1, 2, 1, 4]), 1);
}
