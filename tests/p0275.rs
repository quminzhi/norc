// 275. H-Index II (Medium)
// https://leetcode.com/problems/h-index-ii/
//
// The h-index is the greatest integer h such that at least h papers each have h or more
// citations. Return that index for a nonempty array of nonnegative citation counts, one per
// paper. The array is sorted in nondecreasing order. Use logarithmic time.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn h_index(citations: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0275.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0275")]
fn crossing_point() {
    assert_eq!(Solution::h_index(vec![0, 1, 3, 5, 6]), 3);
    assert_eq!(Solution::h_index(vec![1, 2, 100]), 2);
    assert_eq!(Solution::h_index(vec![2, 2, 2, 2]), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0275")]
fn boundaries() {
    assert_eq!(Solution::h_index(vec![0]), 0);
    assert_eq!(Solution::h_index(vec![0, 0]), 0);
    assert_eq!(Solution::h_index(vec![7]), 1);
    assert_eq!(Solution::h_index(vec![3, 8, 9]), 3);
}
