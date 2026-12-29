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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0063")]
fn exhaustive_three_by_three_obstacle_masks() {
    // Each path has two down steps. The other two moves go right.
    for mask in 0..512 {
        let grid: Vec<Vec<_>> = (0..3)
            .map(|r| (0..3).map(|c| (mask >> (3 * r + c)) & 1).collect())
            .collect();
        let mut expected = 0;
        for first in 0..3 {
            for second in first + 1..4 {
                let (mut r, mut c) = (0, 0);
                let mut open = grid[0][0] == 0;
                for step in 0..4 {
                    if step == first || step == second {
                        r += 1;
                    } else {
                        c += 1;
                    }
                    open &= grid[r][c] == 0;
                }
                expected += i32::from(open);
            }
        }
        assert_eq!(
            Solution::unique_paths_with_obstacles(grid),
            expected,
            "mask={mask:09b}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0063")]
fn a_dead_end_may_have_more_than_i32_paths() {
    // Only the top edge reaches the final column. The open area below overflows
    // ordinary path counters even though the number of complete paths is tiny.
    for size in [20, 36, 100] {
        let mut grid = vec![vec![0; size]; size];
        for row in &mut grid[1..] {
            row[size - 2] = 1;
        }
        assert_eq!(Solution::unique_paths_with_obstacles(grid.clone()), 1);
        grid[0][size - 2] = 1;
        assert_eq!(Solution::unique_paths_with_obstacles(grid), 0);
    }
}
