struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn small_trees() {
    assert_eq!(Solution::num_trees(1), 1);
    assert_eq!(Solution::num_trees(2), 2);
    assert_eq!(Solution::num_trees(3), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn larger_trees() {
    assert_eq!(Solution::num_trees(4), 14);
    assert_eq!(Solution::num_trees(5), 42);
    assert_eq!(Solution::num_trees(10), 16796);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0096")]
fn largest_supported_input() {
    assert_eq!(Solution::num_trees(19), 1_767_263_190);
}
