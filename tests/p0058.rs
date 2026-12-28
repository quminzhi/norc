// 58. Length of Last Word (Easy)
// https://leetcode.com/problems/length-of-last-word/
//
// The input contains English letters and spaces, with at least one word. A word is a maximal
// run of letters. Return the length of the last word, ignoring any spaces after it.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn length_of_last_word(s: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0058.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0058")]
fn examples() {
    assert_eq!(Solution::length_of_last_word("Hello World".to_owned()), 5);
    assert_eq!(
        Solution::length_of_last_word("   fly me   to   the moon  ".to_owned()),
        4
    );
    assert_eq!(
        Solution::length_of_last_word("luffy is still joyboy".to_owned()),
        6
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0058")]
fn one_word() {
    assert_eq!(Solution::length_of_last_word("a".to_owned()), 1);
    assert_eq!(
        Solution::length_of_last_word("   MixedCase   ".to_owned()),
        9
    );
    assert_eq!(Solution::length_of_last_word("rust".to_owned()), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0058")]
fn uneven_spacing() {
    assert_eq!(
        Solution::length_of_last_word("alpha     Z   ".to_owned()),
        1
    );
    assert_eq!(
        Solution::length_of_last_word(" test  a   longerWord".to_owned()),
        10
    );
}
