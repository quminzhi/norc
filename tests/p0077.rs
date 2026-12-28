// 77. Combinations (Medium)
// https://leetcode.com/problems/combinations/
//
// Choose k distinct integers from 1 through n, with 1 <= k <= n <= 20. Return every possible
// choice once. Reordering the same chosen integers does not create another combination. The
// order of the returned combinations is unrestricted.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn combine(n: i32, k: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0077.rs");

struct Solution;

fn check(n: i32, k: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combine(n, k);
    for group in actual.iter_mut().chain(expected.iter_mut()) {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0077")]
fn ordinary_combinations() {
    check(
        4,
        2,
        vec![
            vec![1, 2],
            vec![1, 3],
            vec![1, 4],
            vec![2, 3],
            vec![2, 4],
            vec![3, 4],
        ],
    );
    check(
        5,
        3,
        vec![
            vec![1, 2, 3],
            vec![1, 2, 4],
            vec![1, 2, 5],
            vec![1, 3, 4],
            vec![1, 3, 5],
            vec![1, 4, 5],
            vec![2, 3, 4],
            vec![2, 3, 5],
            vec![2, 4, 5],
            vec![3, 4, 5],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0077")]
fn choose_one() {
    check(1, 1, vec![vec![1]]);
    check(3, 1, vec![vec![1], vec![2], vec![3]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0077")]
fn choose_all_or_all_but_one() {
    check(4, 4, vec![vec![1, 2, 3, 4]]);
    check(
        5,
        4,
        vec![
            vec![1, 2, 3, 4],
            vec![1, 2, 3, 5],
            vec![1, 2, 4, 5],
            vec![1, 3, 4, 5],
            vec![2, 3, 4, 5],
        ],
    );
}
