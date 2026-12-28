// 20. Valid Parentheses (Easy)
// https://leetcode.com/problems/valid-parentheses/
//
// The nonempty string contains at most 10,000 characters, all drawn from ()[]{}. Every
// closing bracket must match the type of the most recently opened bracket that is still
// unmatched. Return true exactly when the whole string is correctly nested and no brackets
// remain unmatched.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn is_valid(s: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0020.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0020")]
fn balanced_and_nested() {
    assert!(Solution::is_valid("()".to_owned()));
    assert!(Solution::is_valid("()[]{}".to_owned()));
    assert!(Solution::is_valid("{[()()]}".to_owned()));
    assert!(Solution::is_valid("([]){}".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0020")]
fn crossed_and_incomplete() {
    assert!(!Solution::is_valid("([)]".to_owned()));
    assert!(!Solution::is_valid("(]".to_owned()));
    assert!(!Solution::is_valid(")(".to_owned()));
    assert!(!Solution::is_valid("[".to_owned()));
    assert!(!Solution::is_valid("}{".to_owned()));
    assert!(!Solution::is_valid("(()".to_owned()));
    assert!(!Solution::is_valid("())".to_owned()));
}
