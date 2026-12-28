struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0279")]
fn squares_and_repetitions() {
    assert_eq!(Solution::num_squares(1), 1);
    assert_eq!(Solution::num_squares(4), 1);
    assert_eq!(Solution::num_squares(12), 3);
    assert_eq!(Solution::num_squares(13), 2);
    assert_eq!(Solution::num_squares(10000), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0279")]
fn up_to_four_terms() {
    assert_eq!(Solution::num_squares(2), 2);
    assert_eq!(Solution::num_squares(3), 3);
    assert_eq!(Solution::num_squares(7), 4);
    assert_eq!(Solution::num_squares(23), 4);
    assert_eq!(Solution::num_squares(28), 4);
}
