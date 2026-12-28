// 216. Combination Sum III (Medium)
// https://leetcode.com/problems/combination-sum-iii/
//
// Find every set of k distinct digits from 1 through 9 with sum n. Use each digit at most
// once and return each set once, in any order. The inputs satisfy 2 <= k <= 9 and 1 <= n <=
// 60.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn combination_sum3(k: i32, n: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0216.rs");

struct Solution;

fn check(k: i32, n: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combination_sum3(k, n);
    for row in actual.iter_mut().chain(expected.iter_mut()) {
        row.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0216")]
fn valid_totals() {
    check(3, 7, vec![vec![1, 2, 4]]);
    check(3, 9, vec![vec![1, 2, 6], vec![1, 3, 5], vec![2, 3, 4]]);
    check(2, 17, vec![vec![8, 9]]);
    check(9, 45, vec![vec![1, 2, 3, 4, 5, 6, 7, 8, 9]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0216")]
fn not_enough_digits() {
    check(4, 1, vec![]);
    check(2, 2, vec![]);
    check(9, 46, vec![]);
}
