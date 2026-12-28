// 244. Shortest Word Distance II (Medium)
// https://leetcode.com/problems/shortest-word-distance-ii/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Initialize WordDistance with a fixed list of words, then answer repeated queries. For two
// distinct words known to occur, shortest returns the smallest absolute difference between
// their positions. The same words may appear many times.

#[cfg(not(feature = "reference"))]
struct WordDistance {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl WordDistance {
    fn new(words_dict: Vec<String>) -> Self {
        todo!()
    }
    fn shortest(&self, word1: String, word2: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0244.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0244")]
fn several_queries() {
    let dict = WordDistance::new(
        ["practice", "makes", "perfect", "coding", "makes"]
            .map(str::to_owned)
            .to_vec(),
    );
    assert_eq!(dict.shortest("coding".into(), "practice".into()), 3);
    assert_eq!(dict.shortest("makes".into(), "coding".into()), 1);
    assert_eq!(dict.shortest("practice".into(), "coding".into()), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0244")]
fn last_occurrence_can_win() {
    let dict = WordDistance::new(
        ["a", "a", "a", "z", "b", "z", "c", "a"]
            .map(str::to_owned)
            .to_vec(),
    );
    assert_eq!(dict.shortest("a".into(), "b".into()), 2);
    assert_eq!(dict.shortest("c".into(), "a".into()), 1);
    assert_eq!(dict.shortest("b".into(), "c".into()), 2);
    assert_eq!(dict.shortest("z".into(), "b".into()), 1);
}
