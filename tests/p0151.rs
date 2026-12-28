// 151. Reverse Words in a String (Medium)
// https://leetcode.com/problems/reverse-words-in-a-string/
//
// A word is a maximal run of non-space characters. Return the words in reverse order,
// separated by exactly one space, with no leading or trailing spaces. Preserve every
// character inside each word. The input has at least one word and at most 10,000 characters,
// all English letters, digits or spaces.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn reverse_words(s: String) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0151.rs");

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
