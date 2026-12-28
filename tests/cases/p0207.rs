struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0207")]
fn acyclic() {
    assert!(Solution::can_finish(1, vec![]));
    assert!(Solution::can_finish(2, vec![vec![1, 0]]));
    assert!(Solution::can_finish(
        5,
        vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0207")]
fn cycles() {
    assert!(!Solution::can_finish(2, vec![vec![0, 1], vec![1, 0]]));
    assert!(!Solution::can_finish(
        4,
        vec![vec![2, 1], vec![3, 2], vec![1, 3]]
    ));
    assert!(!Solution::can_finish(1, vec![vec![0, 0]]));
}
