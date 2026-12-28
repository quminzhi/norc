// 131. Palindrome Partitioning (Medium)
// https://leetcode.com/problems/palindrome-partitioning/
//
// Split a string of 1 to 16 lowercase English letters into nonempty contiguous pieces. Every
// piece must read the same in both directions. Return each possible partition exactly once.
// Keep the pieces of each partition in their original order. The order of the partitions in
// the result is unrestricted.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn partition(s: String) -> Vec<Vec<String>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0131.rs");

struct Solution;

fn check(s: &str, expected: &[&[&str]]) {
    let mut got = Solution::partition(s.into());
    let mut want: Vec<Vec<String>> = expected
        .iter()
        .map(|row| row.iter().map(|s| s.to_string()).collect())
        .collect();
    got.sort();
    want.sort();
    assert_eq!(got, want, "input: {s}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0131")]
fn keep_piece_order() {
    check("aab", &[&["a", "a", "b"], &["aa", "b"]]);
    check("abc", &[&["a", "b", "c"]]);
    check("z", &[&["z"]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0131")]
fn nested_and_overlapping_palindromes() {
    check(
        "abba",
        &[&["a", "b", "b", "a"], &["a", "bb", "a"], &["abba"]],
    );
    check(
        "abab",
        &[&["a", "b", "a", "b"], &["aba", "b"], &["a", "bab"]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0131")]
fn repeated_letters_allow_distinct_cuts() {
    check(
        "aaa",
        &[&["a", "a", "a"], &["aa", "a"], &["a", "aa"], &["aaa"]],
    );
    check(
        "aabb",
        &[
            &["a", "a", "b", "b"],
            &["aa", "b", "b"],
            &["a", "a", "bb"],
            &["aa", "bb"],
        ],
    );
}
