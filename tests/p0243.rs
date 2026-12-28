// 243. Shortest Word Distance (Easy)
// https://leetcode.com/problems/shortest-word-distance/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Given a list of words and two distinct query words that both occur, return the smallest
// absolute difference between indices of their occurrences. Adjacent words have distance 1.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn shortest_distance(words_dict: Vec<String>, word1: String, word2: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0243.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0243")]
fn nearest_pair() {
    assert_eq!(
        Solution::shortest_distance(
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
        Solution::shortest_distance(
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
        Solution::shortest_distance(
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
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0243")]
fn repeated_occurrences() {
    assert_eq!(
        Solution::shortest_distance(
            vec!["a".to_owned(), "b".to_owned()],
            "a".to_owned(),
            "b".to_owned()
        ),
        1
    );
    assert_eq!(
        Solution::shortest_distance(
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
        Solution::shortest_distance(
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
