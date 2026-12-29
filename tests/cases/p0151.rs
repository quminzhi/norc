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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0151")]
fn case_digits_and_multiple_space_runs() {
    for (s, expected) in [
        ("X yZ", "yZ X"),
        ("1  22   333    4444", "4444 333 22 1"),
        ("    007 a0 a0 0a", "0a a0 a0 007"),
        ("hi    Hi HI  ", "HI Hi hi"),
        ("    end     ", "end"),
    ] {
        assert_eq!(Solution::reverse_words(s.to_owned()), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0151")]
fn maximum_length_input() {
    let input = format!(
        "{}a{}2{}",
        " ".repeat(3333),
        " ".repeat(3333),
        " ".repeat(3332)
    );
    assert_eq!(Solution::reverse_words(input), "2 a");
    let word = "ab".repeat(5000);
    assert_eq!(Solution::reverse_words(word.clone()), word);
}
