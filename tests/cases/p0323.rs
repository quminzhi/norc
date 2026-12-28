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
