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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0246")]
fn all_center_digits_between_a_valid_outer_pair() {
    for digit in 0..=9 {
        let text = format!("96{digit}96");
        assert_eq!(
            Solution::is_strobogrammatic(text),
            matches!(digit, 0 | 1 | 8)
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0246")]
fn valid_digits_in_the_wrong_order_still_fail() {
    for s in ["1", "8", "96", "6009", "9006", "1691", "986"] {
        assert!(Solution::is_strobogrammatic(s.into()), "{s}");
    }
    for s in ["9", "99", "696", "109", "6189", "8180", "6606"] {
        assert!(!Solution::is_strobogrammatic(s.into()), "{s}");
    }
}
