struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0246")]
fn rotational_symmetry() {
    assert!(Solution::is_strobogrammatic("0".to_owned()));
    assert!(Solution::is_strobogrammatic("69".to_owned()));
    assert!(Solution::is_strobogrammatic("88".to_owned()));
    assert!(Solution::is_strobogrammatic("101".to_owned()));
    assert!(Solution::is_strobogrammatic("619".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0246")]
fn invalid_or_mismatched() {
    assert!(!Solution::is_strobogrammatic("2".to_owned()));
    assert!(!Solution::is_strobogrammatic("962".to_owned()));
    assert!(!Solution::is_strobogrammatic("6".to_owned()));
    assert!(!Solution::is_strobogrammatic("66".to_owned()));
    assert!(!Solution::is_strobogrammatic("10".to_owned()));
    assert!(!Solution::is_strobogrammatic("8189".to_owned()));
}
