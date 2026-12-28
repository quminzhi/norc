struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0219")]
fn exact_distance() {
    assert!(Solution::contains_nearby_duplicate(vec![1, 2, 3, 1], 3));
    assert!(!Solution::contains_nearby_duplicate(vec![1, 2, 3, 1], 2));
    assert!(!Solution::contains_nearby_duplicate(
        vec![1, 2, 3, 1, 2, 3],
        2
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0219")]
fn nearby_and_overlapping() {
    assert!(Solution::contains_nearby_duplicate(vec![1, 0, 1, 1], 1));
    assert!(!Solution::contains_nearby_duplicate(vec![3, 3], 0));
    assert!(Solution::contains_nearby_duplicate(vec![-3, 2, -3], 9));
    assert!(!Solution::contains_nearby_duplicate(vec![1], 2));
}
