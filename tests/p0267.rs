// 267. Palindrome Permutation II (Medium)
// https://leetcode.com/problems/palindrome-permutation-ii/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Return all distinct palindromes formed by permuting every character of a nonempty lowercase
// English string of length at most 16. Return an empty vector if impossible. Any order is
// accepted.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn generate_palindromes(s: String) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0267.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0267")]
fn different_centers() {
    let mut items = Solution::generate_palindromes("aabb".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["abba".to_owned(), "baab".to_owned()]);
    let mut items = Solution::generate_palindromes("aabbc".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["abcba".to_owned(), "bacab".to_owned()]);
    let mut items = Solution::generate_palindromes("aac".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["aca".to_owned()]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0267")]
fn impossible_and_identical() {
    let mut items = Solution::generate_palindromes("abc".to_owned());
    items.sort_unstable();
    assert_eq!(items, Vec::<String>::new());
    let mut items = Solution::generate_palindromes("zzzz".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["zzzz".to_owned()]);
    let mut items = Solution::generate_palindromes("a".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["a".to_owned()]);
    let mut items = Solution::generate_palindromes("aaaabb".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "aabbaa".to_owned(),
            "abaaba".to_owned(),
            "baaaab".to_owned()
        ]
    );
}
