// 310. Minimum Height Trees (Medium)
// https://leetcode.com/problems/minimum-height-trees/
//
// An undirected tree has n vertices (n >= 1) labeled 0 through n-1. Pick a root to minimize
// the greatest edge distance to any vertex. Return all minimizing labels in any order.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0310.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0310")]
fn one_or_two_centers() {
    let mut items = Solution::find_min_height_trees(4, vec![vec![1, 0], vec![1, 2], vec![1, 3]]);
    items.sort_unstable();
    assert_eq!(items, vec![1]);
    let mut items = Solution::find_min_height_trees(
        6,
        vec![vec![3, 0], vec![3, 1], vec![3, 2], vec![3, 4], vec![5, 4]],
    );
    items.sort_unstable();
    assert_eq!(items, vec![3, 4]);
    let mut items =
        Solution::find_min_height_trees(5, vec![vec![0, 1], vec![1, 2], vec![2, 3], vec![3, 4]]);
    items.sort_unstable();
    assert_eq!(items, vec![2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0310")]
fn small_and_skewed() {
    let mut items = Solution::find_min_height_trees(1, vec![]);
    items.sort_unstable();
    assert_eq!(items, vec![0]);
    let mut items = Solution::find_min_height_trees(2, vec![vec![1, 0]]);
    items.sort_unstable();
    assert_eq!(items, vec![0, 1]);
    let mut items = Solution::find_min_height_trees(
        6,
        vec![vec![0, 2], vec![1, 2], vec![1, 3], vec![4, 3], vec![4, 5]],
    );
    items.sort_unstable();
    assert_eq!(items, vec![1, 3]);
}
