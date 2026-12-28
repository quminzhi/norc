struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0151")]
fn reverse_the_order() {
    assert_eq!(
        Solution::reverse_words("the sky is blue".into()),
        "blue is sky the"
    );
    assert_eq!(
        Solution::reverse_words("code in Rust 2026".into()),
        "2026 Rust in code"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0151")]
fn normalize_spaces() {
    assert_eq!(
        Solution::reverse_words("  hello world  ".into()),
        "world hello"
    );
    assert_eq!(
        Solution::reverse_words("a good   example".into()),
        "example good a"
    );
    assert_eq!(Solution::reverse_words("   x  2A   3  ".into()), "3 2A x");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0151")]
fn one_word() {
    assert_eq!(Solution::reverse_words("Rust".into()), "Rust");
    assert_eq!(Solution::reverse_words("  123  ".into()), "123");
    assert_eq!(Solution::reverse_words("z".into()), "z");
}
