struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0331")]
fn complete_trees() {
    assert!(Solution::is_valid_serialization("#".to_owned()));
    assert!(Solution::is_valid_serialization("9,#,#".to_owned()));
    assert!(Solution::is_valid_serialization(
        "9,3,4,#,#,1,#,#,2,#,6,#,#".to_owned()
    ));
    assert!(Solution::is_valid_serialization("12,#,34,#,#".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0331")]
fn missing_or_surplus_tokens() {
    assert!(!Solution::is_valid_serialization("1,#".to_owned()));
    assert!(!Solution::is_valid_serialization("9,#,#,1".to_owned()));
    assert!(!Solution::is_valid_serialization("#,#".to_owned()));
    assert!(!Solution::is_valid_serialization("1,2,#,#".to_owned()));
}
