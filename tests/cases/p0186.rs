struct Solution;

fn check(input: &str, expected: &str) {
    let mut chars: Vec<_> = input.chars().collect();
    Solution::reverse_words(&mut chars);
    assert_eq!(
        chars.into_iter().collect::<String>(),
        expected,
        "input {input:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0186")]
fn mixed_lengths_and_case() {
    check("the sky is blue", "blue is sky the");
    check("a good example", "example good a");
    check("Hello 2025 Rust", "Rust 2025 Hello");
    check("a b c d", "d c b a");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0186")]
fn one_word_and_repetitions() {
    check("A", "A");
    check("hello", "hello");
    check("go go now", "now go go");
}
