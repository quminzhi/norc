struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0340")]
fn sliding_window() {
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("eceba".to_owned(), 2),
        3
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("aabbcc".to_owned(), 2),
        4
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("abaccc".to_owned(), 2),
        4
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0340")]
fn limits_and_multibyte_chars() {
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("x".to_owned(), 0),
        0
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("aaaa".to_owned(), 1),
        4
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("rust".to_owned(), 7),
        4
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("aééß".to_owned(), 2),
        3
    );
}
