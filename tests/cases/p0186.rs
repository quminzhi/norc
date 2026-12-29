struct Solution;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0186")]
fn preserve_mixed_case_and_digit_sequences_within_words() {
    check("01 002 0003", "0003 002 01");
    check("aA Aa", "Aa aA");
    check("x AbCdE Z zYxWvU", "zYxWvU Z AbCdE x");
    check("hello hello world world", "world world hello hello");
    check("X1 a X1", "X1 a X1");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0186")]
fn reversing_twice_restores_all_characters() {
    for n in [2, 3, 9, 20, 110] {
        let words = (1..=n).map(|i| format!("w{i}")).collect::<Vec<_>>();
        let input = words.join(" ");
        let expected = words.iter().rev().cloned().collect::<Vec<_>>().join(" ");
        let mut chars: Vec<_> = input.chars().collect();
        Solution::reverse_words(&mut chars);
        assert_eq!(chars.iter().collect::<String>(), expected);
        Solution::reverse_words(&mut chars);
        assert_eq!(chars.iter().collect::<String>(), input);
    }
}
