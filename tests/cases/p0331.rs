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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0331")]
fn correct_token_counts_but_a_subtree_ends_too_soon() {
    for text in [
        "#,7,#",
        "1,#,#,2,#",
        "10,12,#,#,#,34,#",
        "0,#,#,0,0,#,#",
        "9,8,#,#,7,#,#,6,#",
    ] {
        assert!(!Solution::is_valid_serialization(text.into()), "{text}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0331")]
fn chains_must_consume_the_final_null() {
    for len in [2, 3, 9, 100, 1000] {
        let left = format!("{}{}#", "7,".repeat(len), "#,".repeat(len));
        let right = format!("{}#", "10,#,".repeat(len));
        for text in [left, right] {
            assert!(Solution::is_valid_serialization(text.clone()));
            assert!(!Solution::is_valid_serialization(
                text[..text.len() - 2].into()
            ));
            assert!(!Solution::is_valid_serialization(format!("{text},#")));
        }
    }
}
