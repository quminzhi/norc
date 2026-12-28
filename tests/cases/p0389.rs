struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0389")]
fn inserted_letter() {
    assert_eq!(
        Solution::find_the_difference("abcd".to_owned(), "abcde".to_owned()),
        'e'
    );
    assert_eq!(
        Solution::find_the_difference("".to_owned(), "y".to_owned()),
        'y'
    );
    assert_eq!(
        Solution::find_the_difference("abc".to_owned(), "zcba".to_owned()),
        'z'
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0389")]
fn repeated_letters() {
    assert_eq!(
        Solution::find_the_difference("a".to_owned(), "aa".to_owned()),
        'a'
    );
    assert_eq!(
        Solution::find_the_difference("abac".to_owned(), "baaca".to_owned()),
        'a'
    );
    assert_eq!(
        Solution::find_the_difference("aaaa".to_owned(), "aabaa".to_owned()),
        'b'
    );
}
