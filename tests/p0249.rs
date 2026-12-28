// 249. Group Shifted Strings (Medium)
// https://leetcode.com/problems/group-shifted-strings/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Group nonempty lowercase English strings that can be transformed into each other by
// shifting every letter by the same amount, wrapping around after z. Retain duplicate
// strings. Groups and their members may appear in any order.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn group_strings(strings: Vec<String>) -> Vec<Vec<String>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0249.rs");

struct Solution;

fn check(words: Vec<String>, mut expected: Vec<Vec<String>>) {
    let mut actual = Solution::group_strings(words);
    for row in actual.iter_mut().chain(expected.iter_mut()) {
        row.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0249")]
fn wraparound_and_lengths() {
    check(
        vec![
            "abc".to_owned(),
            "bcd".to_owned(),
            "acef".to_owned(),
            "xyz".to_owned(),
            "az".to_owned(),
            "ba".to_owned(),
            "a".to_owned(),
            "z".to_owned(),
        ],
        vec![
            vec!["abc".to_owned(), "bcd".to_owned(), "xyz".to_owned()],
            vec!["acef".to_owned()],
            vec!["az".to_owned(), "ba".to_owned()],
            vec!["a".to_owned(), "z".to_owned()],
        ],
    );
    check(
        vec![
            "ab".to_owned(),
            "bc".to_owned(),
            "za".to_owned(),
            "zz".to_owned(),
        ],
        vec![
            vec!["ab".to_owned(), "bc".to_owned(), "za".to_owned()],
            vec!["zz".to_owned()],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0249")]
fn multiplicity() {
    check(vec!["a".to_owned()], vec![vec!["a".to_owned()]]);
    check(
        vec![
            "aa".to_owned(),
            "aa".to_owned(),
            "dd".to_owned(),
            "d".to_owned(),
        ],
        vec![
            vec!["aa".to_owned(), "aa".to_owned(), "dd".to_owned()],
            vec!["d".to_owned()],
        ],
    );
    check(
        vec!["ax".to_owned(), "ya".to_owned(), "ax".to_owned()],
        vec![
            vec!["ax".to_owned(), "ax".to_owned()],
            vec!["ya".to_owned()],
        ],
    );
}
