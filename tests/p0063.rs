// 63. Unique Paths II (Medium)
// https://leetcode.com/problems/unique-paths-ii/
//
// Count paths from the top-left to the bottom-right of a nonempty rectangular grid. Move one
// step right or down at a time. Cells containing 0 are open and cells containing 1 are
// blocked, including either endpoint. The answer fits in a signed 32-bit integer.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn unique_paths_with_obstacles(obstacle_grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0063.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0063")]
fn go_around_a_block() {
    assert_eq!(
        Solution::unique_paths_with_obstacles(vec![vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]]),
        2
    );
    assert_eq!(
        Solution::unique_paths_with_obstacles(vec![vec![0, 1], vec![0, 0]]),
        1
    );
    assert_eq!(
        Solution::unique_paths_with_obstacles(vec![vec![0, 0, 0], vec![0, 0, 0]]),
        3
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0063")]
fn blocked_endpoint_or_only_cell() {
    assert_eq!(Solution::unique_paths_with_obstacles(vec![vec![0]]), 1);
    assert_eq!(Solution::unique_paths_with_obstacles(vec![vec![1]]), 0);
    assert_eq!(
        Solution::unique_paths_with_obstacles(vec![vec![1, 0], vec![0, 0]]),
        0
    );
    assert_eq!(
        Solution::unique_paths_with_obstacles(vec![vec![0, 0], vec![0, 1]]),
        0
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0063")]
fn no_route_or_narrow_grid() {
    assert_eq!(
        Solution::unique_paths_with_obstacles(vec![vec![0, 0, 1, 0]]),
        0
    );
    assert_eq!(
        Solution::unique_paths_with_obstacles(vec![vec![0], vec![0], vec![0]]),
        1
    );
    assert_eq!(
        Solution::unique_paths_with_obstacles(vec![vec![0, 0, 0], vec![1, 1, 1], vec![0, 0, 0]]),
        0
    );
}
