struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0020")]
fn balanced_and_nested() {
    assert!(Solution::is_valid("()".to_owned()));
    assert!(Solution::is_valid("()[]{}".to_owned()));
    assert!(Solution::is_valid("{[()()]}".to_owned()));
    assert!(Solution::is_valid("([]){}".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0020")]
fn crossed_and_incomplete() {
    assert!(!Solution::is_valid("([)]".to_owned()));
    assert!(!Solution::is_valid("(]".to_owned()));
    assert!(!Solution::is_valid(")(".to_owned()));
    assert!(!Solution::is_valid("[".to_owned()));
    assert!(!Solution::is_valid("}{".to_owned()));
    assert!(!Solution::is_valid("(()".to_owned()));
    assert!(!Solution::is_valid("())".to_owned()));
}
