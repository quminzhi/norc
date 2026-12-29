// 288. Unique Word Abbreviation (Medium)
// https://leetcode.com/problems/unique-word-abbreviation/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// A word longer than two letters abbreviates to its first letter, its count of omitted
// letters, and its last letter. Words of length one or two stay intact. For a dictionary of
// nonempty lowercase English words, is_unique is true when no different dictionary word has
// the same abbreviation. Repeated copies of the query word are harmless.

struct ValidWordAbbr {}
#[allow(unused_variables)]
impl ValidWordAbbr {
    fn new(dictionary: Vec<String>) -> Self {
        todo!()
    }
    fn is_unique(&self, word: String) -> bool {
        todo!()
    }
}

// Local tests only
include!("cases/p0288.rs");
