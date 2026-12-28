// 320. Generalized Abbreviation (Medium)
// https://leetcode.com/problems/generalized-abbreviation/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Abbreviate a nonempty lowercase word of at most 15 letters by keeping any subset of its
// characters and replacing each maximal run of omitted characters with its decimal length.
// Generate every distinct abbreviation exactly once, in any order.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn generate_abbreviations(word: String) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0320.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0320")]
fn short_words() {
    let mut items = Solution::generate_abbreviations("a".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["1".to_owned(), "a".to_owned()]);
    let mut items = Solution::generate_abbreviations("ab".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "1b".to_owned(),
            "2".to_owned(),
            "a1".to_owned(),
            "ab".to_owned()
        ]
    );
    let mut items = Solution::generate_abbreviations("aaa".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "1a1".to_owned(),
            "1aa".to_owned(),
            "2a".to_owned(),
            "3".to_owned(),
            "a1a".to_owned(),
            "a2".to_owned(),
            "aa1".to_owned(),
            "aaa".to_owned()
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0320")]
fn separated_or_merged_runs() {
    let mut items = Solution::generate_abbreviations("abc".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "1b1".to_owned(),
            "1bc".to_owned(),
            "2c".to_owned(),
            "3".to_owned(),
            "a1c".to_owned(),
            "a2".to_owned(),
            "ab1".to_owned(),
            "abc".to_owned()
        ]
    );
    let mut items = Solution::generate_abbreviations("word".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "1o1d".to_owned(),
            "1o2".to_owned(),
            "1or1".to_owned(),
            "1ord".to_owned(),
            "2r1".to_owned(),
            "2rd".to_owned(),
            "3d".to_owned(),
            "4".to_owned(),
            "w1r1".to_owned(),
            "w1rd".to_owned(),
            "w2d".to_owned(),
            "w3".to_owned(),
            "wo1d".to_owned(),
            "wo2".to_owned(),
            "wor1".to_owned(),
            "word".to_owned()
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0320")]
fn multi_digit_run_lengths() {
    let all = Solution::generate_abbreviations("abcdefghijk".into());
    let unique: std::collections::HashSet<_> = all.iter().map(String::as_str).collect();
    assert_eq!(all.len(), 1 << 11);
    assert_eq!(all.len(), unique.len());
    for x in ["11", "10k", "a10", "5f5", "abcdefghijk"] {
        assert!(unique.contains(x));
    }
}
