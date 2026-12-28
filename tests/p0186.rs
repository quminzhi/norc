// 186. Reverse Words in a String II (Medium)
// https://leetcode.com/problems/reverse-words-in-a-string-ii/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Reverse the order of the words in a mutable character array without changing the order of
// characters within any word. Use only constant extra space and modify the array in place.
// The nonempty input contains English letters and digits, with exactly one space between
// words and no surrounding spaces.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn reverse_words(s: &mut Vec<char>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0186.rs");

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
