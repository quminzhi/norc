struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0394")]
fn adjacent_and_plain() {
    assert_eq!(Solution::decode_string("abc".to_owned()), "abc".to_owned());
    assert_eq!(
        Solution::decode_string("3[a]2[bc]".to_owned()),
        "aaabcbc".to_owned()
    );
    assert_eq!(
        Solution::decode_string("2[abc]3[cd]ef".to_owned()),
        "abcabccdcdcdef".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0394")]
fn nested_and_multidigit() {
    assert_eq!(
        Solution::decode_string("3[a2[c]]".to_owned()),
        "accaccacc".to_owned()
    );
    assert_eq!(
        Solution::decode_string("10[z]".to_owned()),
        "zzzzzzzzzz".to_owned()
    );
    assert_eq!(
        Solution::decode_string("ab2[c1[d]]e".to_owned()),
        "abcdcde".to_owned()
    );
}
