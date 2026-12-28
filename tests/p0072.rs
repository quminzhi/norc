// 72. Edit Distance (Medium)
// https://leetcode.com/problems/edit-distance/
//
// Find the minimum number of single-letter edits that transform word1 into word2. Each
// insertion, deletion, or replacement costs one. Swapping two letters is not a single edit.
// Both words contain only lowercase English letters, and either may be empty.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn min_distance(word1: String, word2: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0072.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0072")]
fn examples() {
    assert_eq!(
        Solution::min_distance("horse".to_owned(), "ros".to_owned()),
        3
    );
    assert_eq!(
        Solution::min_distance("intention".to_owned(), "execution".to_owned()),
        5
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0072")]
fn empty_or_equal() {
    assert_eq!(Solution::min_distance("".to_owned(), "".to_owned()), 0);
    assert_eq!(Solution::min_distance("".to_owned(), "rust".to_owned()), 4);
    assert_eq!(Solution::min_distance("abc".to_owned(), "".to_owned()), 3);
    assert_eq!(
        Solution::min_distance("same".to_owned(), "same".to_owned()),
        0
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0072")]
fn different_edit_types() {
    assert_eq!(
        Solution::min_distance("cat".to_owned(), "cut".to_owned()),
        1
    );
    assert_eq!(
        Solution::min_distance("cat".to_owned(), "coat".to_owned()),
        1
    );
    assert_eq!(
        Solution::min_distance("coat".to_owned(), "cat".to_owned()),
        1
    );
    assert_eq!(Solution::min_distance("ab".to_owned(), "ba".to_owned()), 2);
    assert_eq!(
        Solution::min_distance("kitten".to_owned(), "sitting".to_owned()),
        3
    );
}
