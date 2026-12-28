// 274. H-Index (Medium)
// https://leetcode.com/problems/h-index/
//
// The h-index is the greatest integer h such that at least h papers each have h or more
// citations. Return that index for a nonempty array of nonnegative citation counts, one per
// paper. The input can be in any order.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn h_index(citations: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0274.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0274")]
fn varied_counts() {
    assert_eq!(Solution::h_index(vec![3, 0, 6, 1, 5]), 3);
    assert_eq!(Solution::h_index(vec![1, 3, 1]), 1);
    assert_eq!(Solution::h_index(vec![8, 3, 3, 3, 2]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0274")]
fn boundaries() {
    assert_eq!(Solution::h_index(vec![0]), 0);
    assert_eq!(Solution::h_index(vec![0, 0]), 0);
    assert_eq!(Solution::h_index(vec![1000]), 1);
    assert_eq!(Solution::h_index(vec![9, 8, 7]), 3);
}
