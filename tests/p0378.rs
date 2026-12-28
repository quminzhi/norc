// 378. Kth Smallest Element in a Sorted Matrix (Medium)
// https://leetcode.com/problems/kth-smallest-element-in-a-sorted-matrix/
//
// In a nonempty square matrix, each row and column is sorted in nondecreasing order. Return
// the kth smallest value, counting duplicates separately. The one-based rank k is valid. Use
// less space than a full copy of the matrix.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn kth_smallest(matrix: Vec<Vec<i32>>, k: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0378.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0378")]
fn mixed_rows() {
    assert_eq!(
        Solution::kth_smallest(vec![vec![1, 5, 9], vec![10, 11, 13], vec![12, 13, 15]], 8),
        13
    );
    assert_eq!(Solution::kth_smallest(vec![vec![1, 3], vec![2, 4]], 2), 2);
    assert_eq!(
        Solution::kth_smallest(vec![vec![-9, -5], vec![-8, -2]], 3),
        -5
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0378")]
fn ties_and_endpoints() {
    assert_eq!(Solution::kth_smallest(vec![vec![-5]], 1), -5);
    assert_eq!(Solution::kth_smallest(vec![vec![0, 0], vec![0, 0]], 3), 0);
    assert_eq!(
        Solution::kth_smallest(vec![vec![-1000000000, 1], vec![2, 1000000000]], 1),
        -1000000000
    );
    assert_eq!(Solution::kth_smallest(vec![vec![1, 1], vec![1, 8]], 4), 8);
}
