// 387. First Unique Character in a String (Easy)
// https://leetcode.com/problems/first-unique-character-in-a-string/
//
// Return the zero-based index of the first letter that occurs exactly once in a nonempty
// lowercase English string, or -1 if every letter repeats.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn first_uniq_char(s: String) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0387.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0387")]
fn first_and_last() {
    assert_eq!(Solution::first_uniq_char("leetcode".to_owned()), 0);
    assert_eq!(Solution::first_uniq_char("loveleetcode".to_owned()), 2);
    assert_eq!(Solution::first_uniq_char("aabbz".to_owned()), 4);
    assert_eq!(Solution::first_uniq_char("x".to_owned()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0387")]
fn repeats() {
    assert_eq!(Solution::first_uniq_char("aabb".to_owned()), -1);
    assert_eq!(Solution::first_uniq_char("aaa".to_owned()), -1);
    assert_eq!(Solution::first_uniq_char("abcabcde".to_owned()), 6);
}
