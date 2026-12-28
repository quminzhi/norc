// 17. Letter Combinations of a Phone Number (Medium)
// https://leetcode.com/problems/letter-combinations-of-a-phone-number/
//
// For each digit in the input, choose one of its telephone keypad letters. Return every
// possible string, preserving the order of the digits. The result order is arbitrary. The
// input contains 1 to 4 digits from 2 to 9. Use 2=abc, 3=def, 4=ghi, 5=jkl, 6=mno, 7=pqrs, 8=tuv and
// 9=wxyz.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn letter_combinations(digits: String) -> Vec<String> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0017.rs");

struct Solution;

fn check(digits: String, mut expected: Vec<&str>) {
    let mut words = Solution::letter_combinations(digits);
    words.sort_unstable();
    expected.sort_unstable();
    assert_eq!(words, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0017")]
fn single_keys() {
    check("2".to_owned(), vec!["a", "b", "c"]);
    check("7".to_owned(), vec!["p", "q", "r", "s"]);
    check("9".to_owned(), vec!["w", "x", "y", "z"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0017")]
fn ordered_digits_and_repetition() {
    check(
        "23".to_owned(),
        vec!["ad", "ae", "af", "bd", "be", "bf", "cd", "ce", "cf"],
    );
    check(
        "92".to_owned(),
        vec![
            "wa", "wb", "wc", "xa", "xb", "xc", "ya", "yb", "yc", "za", "zb", "zc",
        ],
    );
    check(
        "44".to_owned(),
        vec!["gg", "gh", "gi", "hg", "hh", "hi", "ig", "ih", "ii"],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0017")]
fn four_keys_cover_all_choices() {
    let words = Solution::letter_combinations("5678".to_owned());
    assert_eq!(words.len(), 3 * 3 * 4 * 3);
    let keys = ["jkl", "mno", "pqrs", "tuv"];
    for word in &words {
        assert_eq!(word.chars().count(), keys.len());
        assert!(word
            .chars()
            .zip(keys)
            .all(|(c, letters)| letters.contains(c)));
    }
    let distinct: std::collections::HashSet<_> = words.iter().collect();
    assert_eq!(distinct.len(), words.len());
}
