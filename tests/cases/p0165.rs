struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn numeric_instead_of_lexical() {
    assert_eq!(Solution::compare_version("1.2".into(), "1.10".into()), -1);
    assert_eq!(Solution::compare_version("1.101".into(), "1.20".into()), 1);
    assert_eq!(
        Solution::compare_version("1.2147483647".into(), "1.1".into()),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn zeros_are_not_significant() {
    assert_eq!(Solution::compare_version("1.01".into(), "1.001".into()), 0);
    assert_eq!(Solution::compare_version("1.0".into(), "1.0.0.0".into()), 0);
    assert_eq!(Solution::compare_version("000".into(), "0.0.00".into()), 0);
    assert_eq!(Solution::compare_version("2".into(), "02".into()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0165")]
fn first_difference_wins() {
    assert_eq!(Solution::compare_version("0.1".into(), "1.0".into()), -1);
    assert_eq!(Solution::compare_version("1.0.0.1".into(), "1".into()), 1);
    assert_eq!(Solution::compare_version("4".into(), "4.0.01".into()), -1);
    assert_eq!(
        Solution::compare_version("3.0".into(), "2.999.999".into()),
        1
    );
}
