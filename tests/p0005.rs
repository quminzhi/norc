// 5. Longest Palindromic Substring (Medium)
// https://leetcode.com/problems/longest-palindromic-substring/
//
// Return a longest contiguous substring that reads the same from both ends. Ties may be
// resolved arbitrarily. The input contains 1 to 1,000 digits or English letters, and letter
// case matters.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0005.rs");

struct Solution;

fn check(s: String, allowed: Vec<&str>) {
    let answer = Solution::longest_palindrome(s);
    assert!(
        allowed.contains(&answer.as_str()),
        "got {answer:?}, expected one of {allowed:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0005")]
fn odd_and_even_lengths() {
    check("cbbd".to_owned(), vec!["bb"]);
    check("racecar".to_owned(), vec!["racecar"]);
    check("bananas".to_owned(), vec!["anana"]);
    check("abbaef".to_owned(), vec!["abba"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0005")]
fn ties_are_allowed() {
    check("babad".to_owned(), vec!["bab", "aba"]);
    check("ac".to_owned(), vec!["a", "c"]);
    check("Aa".to_owned(), vec!["A", "a"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0005")]
fn single_and_repeated() {
    check("8".to_owned(), vec!["8"]);
    check("zzzz".to_owned(), vec!["zzzz"]);
    check("21120".to_owned(), vec!["2112"]);
}
