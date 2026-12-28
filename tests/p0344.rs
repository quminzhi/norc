// 344. Reverse String (Easy)
// https://leetcode.com/problems/reverse-string/
//
// Reverse the order of the characters in a nonempty character vector in place. Use constant
// extra memory. All characters are printable ASCII.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn reverse_string(s: &mut Vec<char>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0344.rs");

struct Solution;

fn check(input: String, expected: &str) {
    let mut s: Vec<char> = input.chars().collect();
    Solution::reverse_string(&mut s);
    assert_eq!(s.into_iter().collect::<String>(), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0344")]
fn odd_and_even_lengths() {
    check("hello".to_owned(), "olleh");
    check("rust".to_owned(), "tsur");
    check("Hannah".to_owned(), "hannaH");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0344")]
fn preserve_each_character() {
    check("x".to_owned(), "x");
    check("abba".to_owned(), "abba");
    check("a B!".to_owned(), "!B a");
}
