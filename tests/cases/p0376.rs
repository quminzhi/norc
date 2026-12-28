struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0376")]
fn changes_of_direction() {
    assert_eq!(Solution::wiggle_max_length(vec![1, 7, 4, 9, 2, 5]), 6);
    assert_eq!(
        Solution::wiggle_max_length(vec![1, 17, 5, 10, 13, 15, 10, 5, 16, 8]),
        7
    );
    assert_eq!(Solution::wiggle_max_length(vec![3, 1, 2]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0376")]
fn flat_and_monotone() {
    assert_eq!(Solution::wiggle_max_length(vec![4]), 1);
    assert_eq!(Solution::wiggle_max_length(vec![2, 2, 2]), 1);
    assert_eq!(Solution::wiggle_max_length(vec![1, 2, 3, 4]), 2);
    assert_eq!(Solution::wiggle_max_length(vec![5, 4, 4, 1]), 2);
    assert_eq!(Solution::wiggle_max_length(vec![4, 4, 6, 6, 5, 5, 8]), 4);
}
