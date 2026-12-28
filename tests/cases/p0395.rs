struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0395")]
fn split_or_keep() {
    assert_eq!(Solution::longest_substring("aaabb".to_owned(), 3), 3);
    assert_eq!(Solution::longest_substring("ababbc".to_owned(), 2), 5);
    assert_eq!(Solution::longest_substring("abcabc".to_owned(), 2), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0395")]
fn bounds() {
    assert_eq!(Solution::longest_substring("a".to_owned(), 2), 0);
    assert_eq!(Solution::longest_substring("xyz".to_owned(), 1), 3);
    assert_eq!(Solution::longest_substring("abacb".to_owned(), 2), 0);
    assert_eq!(Solution::longest_substring("baaabcbcccc".to_owned(), 3), 11);
    assert_eq!(Solution::longest_substring("baaabcccc".to_owned(), 3), 4);
}
