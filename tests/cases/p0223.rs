struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0223")]
fn overlap_and_containment() {
    assert_eq!(Solution::compute_area(-3, 0, 3, 4, 0, -1, 9, 2), 45);
    assert_eq!(Solution::compute_area(-2, -2, 2, 2, -2, -2, 2, 2), 16);
    assert_eq!(Solution::compute_area(0, 0, 10, 10, 1, 1, 2, 2), 100);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0223")]
fn no_shared_area() {
    assert_eq!(Solution::compute_area(0, 0, 2, 2, 2, 1, 4, 3), 8);
    assert_eq!(Solution::compute_area(-4, -2, -2, 0, 0, 1, 1, 4), 7);
    assert_eq!(Solution::compute_area(0, 0, 0, 5, 0, 0, 2, 3), 6);
}
