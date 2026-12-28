// 22. Generate Parentheses (Medium)
// https://leetcode.com/problems/generate-parentheses/
//
// Generate every well-formed string consisting of exactly n pairs of round parentheses. Every
// opening parenthesis must have a matching closing one, and closing an unopened pair is
// invalid. Return each string once, in any order. The pair count n is between 1 and 8.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0022.rs");

struct Solution;

fn check(n: i32, mut expected: Vec<&str>) {
    let mut actual = Solution::generate_parenthesis(n);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0022")]
fn small_complete_sets() {
    check(1, vec!["()"]);
    check(2, vec!["(())", "()()"]);
    check(3, vec!["((()))", "(()())", "(())()", "()(())", "()()()"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0022")]
fn larger_sets_are_complete_unique_and_balanced() {
    for (n, count) in [(4, 14), (5, 42), (6, 132), (7, 429), (8, 1430)] {
        let words = Solution::generate_parenthesis(n);
        assert_eq!(words.len(), count);
        let unique: std::collections::HashSet<_> = words.iter().collect();
        assert_eq!(unique.len(), count);
        for word in words {
            assert_eq!(word.len(), 2 * n as usize);
            let mut open = 0;
            for c in word.chars() {
                match c {
                    '(' => open += 1,
                    ')' => open -= 1,
                    _ => panic!("unexpected character: {c}"),
                }
                assert!(open >= 0, "unmatched closing parenthesis in {word}");
            }
            assert_eq!(open, 0, "unmatched opening parenthesis in {word}");
        }
    }
}
