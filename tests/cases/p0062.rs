struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn examples() {
    assert_eq!(Solution::unique_paths(3, 7), 28);
    assert_eq!(Solution::unique_paths(3, 2), 3);
    assert_eq!(Solution::unique_paths(2, 3), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn one_possible_path() {
    assert_eq!(Solution::unique_paths(1, 1), 1);
    assert_eq!(Solution::unique_paths(100, 1), 1);
    assert_eq!(Solution::unique_paths(1, 100), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0062")]
fn larger_grids() {
    assert_eq!(Solution::unique_paths(7, 7), 924);
    assert_eq!(Solution::unique_paths(17, 18), 1166803110);
}
