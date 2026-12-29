struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0064")]
fn examples() {
    assert_eq!(
        Solution::min_path_sum(vec![vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]]),
        7
    );
    assert_eq!(
        Solution::min_path_sum(vec![vec![1, 2, 3], vec![4, 5, 6]]),
        12
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0064")]
fn only_one_route() {
    assert_eq!(Solution::min_path_sum(vec![vec![9]]), 9);
    assert_eq!(Solution::min_path_sum(vec![vec![0, 1, 2]]), 3);
    assert_eq!(Solution::min_path_sum(vec![vec![4], vec![3], vec![0]]), 7);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0064")]
fn zeroes_and_detours() {
    assert_eq!(Solution::min_path_sum(vec![vec![0, 0], vec![0, 0]]), 0);
    assert_eq!(
        Solution::min_path_sum(vec![vec![1, 1, 90], vec![3, 90, 90], vec![1, 1, 1]]),
        7
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0064")]
fn compare_small_cost_grids_with_all_six_routes() {
    for mask in 0..512 {
        let g: Vec<Vec<_>> = (0..3)
            .map(|r| (0..3).map(|c| ((mask >> (3 * r + c)) & 1) * 200).collect())
            .collect();
        let candidates = [
            g[0][1] + g[0][2] + g[1][2],
            g[0][1] + g[1][1] + g[1][2],
            g[0][1] + g[1][1] + g[2][1],
            g[1][0] + g[1][1] + g[1][2],
            g[1][0] + g[1][1] + g[2][1],
            g[1][0] + g[2][0] + g[2][1],
        ];
        let expected = g[0][0] + g[2][2] + candidates.iter().min().unwrap();
        assert_eq!(Solution::min_path_sum(g), expected, "mask={mask:09b}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0064")]
fn uniform_grids_count_both_endpoints() {
    for (rows, cols, cost) in [
        (200, 200, 200),
        (1, 200, 5),
        (200, 1, 3),
        (2, 100, 0),
        (17, 19, 7),
    ] {
        assert_eq!(
            Solution::min_path_sum(vec![vec![cost; cols]; rows]),
            cost * (rows + cols - 1) as i32
        );
    }
}
