// 256. Paint House (Medium)
// https://leetcode.com/problems/paint-house/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// A row of houses must be painted using three colors. Each costs row lists that house's
// positive painting cost for each color. Adjacent houses must use different colors. Return
// the smallest possible total.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn min_cost(costs: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0256.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0256")]
fn choose_across_rows() {
    assert_eq!(
        Solution::min_cost(vec![vec![17, 2, 17], vec![16, 16, 5], vec![14, 3, 19]]),
        10
    );
    assert_eq!(Solution::min_cost(vec![vec![7, 6, 2]]), 2);
    assert_eq!(
        Solution::min_cost(vec![vec![1, 10, 10], vec![1, 20, 20]]),
        11
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0256")]
fn ties_and_alternation() {
    assert_eq!(
        Solution::min_cost(vec![vec![2, 2, 2], vec![2, 2, 2], vec![2, 2, 2]]),
        6
    );
    assert_eq!(
        Solution::min_cost(vec![vec![3, 2, 4], vec![4, 2, 1], vec![9, 9, 1]]),
        6
    );
    assert_eq!(
        Solution::min_cost(vec![vec![1, 2, 3], vec![2, 1, 3], vec![1, 2, 3]]),
        3
    );
}
