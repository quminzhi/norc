// 245. Shortest Word Distance III (Medium)
// https://leetcode.com/problems/shortest-word-distance-iii/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Return the smallest distance between distinct positions holding two specified words in the
// list. The query words can be identical. A valid pair always exists.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn shortest_word_distance(words_dict: Vec<String>, word1: String, word2: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0245.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0245")]
fn nearest_pair() {
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "practice".to_owned(),
                "makes".to_owned(),
                "perfect".to_owned(),
                "coding".to_owned(),
                "makes".to_owned()
            ],
            "coding".to_owned(),
            "practice".to_owned()
        ),
        3
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "practice".to_owned(),
                "makes".to_owned(),
                "perfect".to_owned(),
                "coding".to_owned(),
                "makes".to_owned()
            ],
            "makes".to_owned(),
            "coding".to_owned()
        ),
        1
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "practice".to_owned(),
                "makes".to_owned(),
                "perfect".to_owned(),
                "coding".to_owned(),
                "makes".to_owned()
            ],
            "perfect".to_owned(),
            "makes".to_owned()
        ),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0245")]
fn repeated_occurrences() {
    assert_eq!(
        Solution::shortest_word_distance(
            vec!["a".to_owned(), "b".to_owned()],
            "a".to_owned(),
            "b".to_owned()
        ),
        1
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "a".to_owned(),
                "a".to_owned(),
                "c".to_owned(),
                "b".to_owned()
            ],
            "a".to_owned(),
            "b".to_owned()
        ),
        2
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "z".to_owned(),
                "a".to_owned(),
                "b".to_owned(),
                "a".to_owned(),
                "c".to_owned(),
                "z".to_owned()
            ],
            "z".to_owned(),
            "a".to_owned()
        ),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0245")]
fn same_word() {
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "practice".to_owned(),
                "makes".to_owned(),
                "perfect".to_owned(),
                "coding".to_owned(),
                "makes".to_owned()
            ],
            "makes".to_owned(),
            "makes".to_owned()
        ),
        3
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec!["a".to_owned(), "a".to_owned()],
            "a".to_owned(),
            "a".to_owned()
        ),
        1
    );
    assert_eq!(
        Solution::shortest_word_distance(
            vec![
                "x".to_owned(),
                "a".to_owned(),
                "b".to_owned(),
                "x".to_owned(),
                "z".to_owned(),
                "x".to_owned()
            ],
            "x".to_owned(),
            "x".to_owned()
        ),
        2
    );
}
