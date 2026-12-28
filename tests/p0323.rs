// 323. Number of Connected Components in an Undirected Graph (Medium)
// https://leetcode.com/problems/number-of-connected-components-in-an-undirected-graph/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// An undirected graph has n vertices numbered 0 through n-1 and an edge for each pair [a,b].
// Count its connected components, including isolated vertices. The input has no loops or
// duplicate edges.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn count_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0323.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0323")]
fn isolated_vertices() {
    assert_eq!(Solution::count_components(1, vec![]), 1);
    assert_eq!(Solution::count_components(5, vec![]), 5);
    assert_eq!(Solution::count_components(5, vec![vec![3, 4]]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0323")]
fn cycles_and_bridges() {
    assert_eq!(
        Solution::count_components(5, vec![vec![0, 1], vec![1, 2], vec![3, 4]]),
        2
    );
    assert_eq!(
        Solution::count_components(4, vec![vec![0, 1], vec![1, 2], vec![2, 0], vec![3, 2]]),
        1
    );
    assert_eq!(
        Solution::count_components(6, vec![vec![2, 1], vec![0, 2], vec![3, 4], vec![5, 4]]),
        2
    );
}
