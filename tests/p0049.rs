// 49. Group Anagrams (Medium)
// https://leetcode.com/problems/group-anagrams/
//
// Group a nonempty list of lowercase English strings by their letter counts. Two strings
// belong together exactly when one can be rearranged into the other. Preserve repeated
// inputs, including empty strings. Both the groups and their contents may appear in any
// order.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0049.rs");

struct Solution;

fn check(words: Vec<String>, expected: Vec<Vec<&str>>) {
    let mut actual = Solution::group_anagrams(words);
    let mut expected: Vec<Vec<String>> = expected
        .into_iter()
        .map(|group| group.into_iter().map(str::to_owned).collect())
        .collect();
    for group in actual.iter_mut().chain(expected.iter_mut()) {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0049")]
fn several_groups() {
    check(
        vec![
            "eat".to_owned(),
            "tea".to_owned(),
            "tan".to_owned(),
            "ate".to_owned(),
            "nat".to_owned(),
            "bat".to_owned(),
        ],
        vec![vec!["bat"], vec!["tan", "nat"], vec!["eat", "tea", "ate"]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0049")]
fn singleton_and_empty_strings() {
    check(vec!["".to_owned()], vec![vec![""]]);
    check(vec!["z".to_owned()], vec![vec!["z"]]);
    check(
        vec!["".to_owned(), "a".to_owned(), "".to_owned()],
        vec![vec!["", ""], vec!["a"]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0049")]
fn multiplicity_matters() {
    check(
        vec![
            "ab".to_owned(),
            "ab".to_owned(),
            "ba".to_owned(),
            "aa".to_owned(),
            "abb".to_owned(),
            "bba".to_owned(),
        ],
        vec![vec!["ab", "ba", "ab"], vec!["aa"], vec!["abb", "bba"]],
    );
    check(
        vec!["a".to_owned(), "aa".to_owned(), "aaa".to_owned()],
        vec![vec!["a"], vec!["aa"], vec!["aaa"]],
    );
}
