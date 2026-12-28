// 241. Different Ways to Add Parentheses (Medium)
// https://leetcode.com/problems/different-ways-to-add-parentheses/
//
// Given a valid expression containing decimal numbers from 0 to 99 and the binary operators
// +, - and *, return one value for each possible full parenthesization. Preserve duplicate
// values from different groupings. Output order is arbitrary. The expression has at most 20
// characters and all results fit i32.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn diff_ways_to_compute(expression: String) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0241.rs");

struct Solution;

fn check(expression: String, mut expected: Vec<i32>) {
    let mut actual = Solution::diff_ways_to_compute(expression);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0241")]
fn different_groupings() {
    check("2-1-1".to_owned(), vec![0, 2]);
    check("2*3-4*5".to_owned(), vec![-34, -14, -10, -10, 10]);
    check("1+2+3".to_owned(), vec![6, 6]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0241")]
fn multiple_digits() {
    check("11".to_owned(), vec![11]);
    check("10*2+3".to_owned(), vec![23, 50]);
    check("0-12".to_owned(), vec![-12]);
}
