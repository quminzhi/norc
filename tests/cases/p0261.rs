struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0261")]
fn connected_and_disconnected() {
    assert!(Solution::valid_tree(
        5,
        vec![vec![0, 1], vec![0, 2], vec![0, 3], vec![1, 4]]
    ));
    assert!(!Solution::valid_tree(3, vec![vec![0, 1]]));
    assert!(Solution::valid_tree(
        4,
        vec![vec![2, 3], vec![0, 1], vec![2, 1]]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0261")]
fn cycles_and_isolated_vertices() {
    assert!(Solution::valid_tree(1, vec![]));
    assert!(!Solution::valid_tree(2, vec![]));
    assert!(!Solution::valid_tree(
        3,
        vec![vec![0, 1], vec![1, 2], vec![2, 0]]
    ));
    assert!(!Solution::valid_tree(
        4,
        vec![vec![0, 1], vec![1, 2], vec![2, 0]]
    ));
}
