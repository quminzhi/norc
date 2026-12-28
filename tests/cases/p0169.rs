struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn strict_majority() {
    assert_eq!(Solution::majority_element(vec![3, 2, 3]), 3);
    assert_eq!(Solution::majority_element(vec![2, 2, 1, 1, 1, 2, 2]), 2);
    assert_eq!(Solution::majority_element(vec![5, 2, 3, 5, 5, 5]), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn not_necessarily_the_first_value() {
    assert_eq!(Solution::majority_element(vec![1, 3, 3]), 3);
    assert_eq!(Solution::majority_element(vec![1, 2, 0, 0, 0]), 0);
    assert_eq!(
        Solution::majority_element(vec![1000000000, -1000000000, -1000000000]),
        -1000000000
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0169")]
fn unanimous() {
    assert_eq!(Solution::majority_element(vec![7]), 7);
    assert_eq!(Solution::majority_element(vec![-1, -1, -1]), -1);
}
