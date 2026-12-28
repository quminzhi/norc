struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0299")]
fn mixed_matches() {
    assert_eq!(
        Solution::get_hint("1807".to_owned(), "7810".to_owned()),
        "1A3B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("1123".to_owned(), "0111".to_owned()),
        "1A1B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("1122".to_owned(), "2211".to_owned()),
        "0A4B".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0299")]
fn limits_and_repetition() {
    assert_eq!(
        Solution::get_hint("1".to_owned(), "1".to_owned()),
        "1A0B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("0".to_owned(), "1".to_owned()),
        "0A0B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("1122".to_owned(), "0001".to_owned()),
        "0A1B".to_owned()
    );
    assert_eq!(
        Solution::get_hint("0001".to_owned(), "1000".to_owned()),
        "2A2B".to_owned()
    );
}
