struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0351")]
fn short_paths() {
    assert_eq!(Solution::number_of_patterns(1, 1), 9);
    assert_eq!(Solution::number_of_patterns(1, 2), 65);
    assert_eq!(Solution::number_of_patterns(2, 2), 56);
    assert_eq!(Solution::number_of_patterns(3, 3), 320);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0351")]
fn longer_paths() {
    assert_eq!(Solution::number_of_patterns(4, 4), 1624);
    assert_eq!(Solution::number_of_patterns(9, 9), 140704);
    assert_eq!(Solution::number_of_patterns(1, 9), 389497);
    assert_eq!(Solution::number_of_patterns(4, 9), 389112);
}
