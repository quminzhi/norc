// 39. Combination Sum (Medium)
// https://leetcode.com/problems/combination-sum/
//
// Return every distinct combination of candidate values summing to target. A value may be
// reused any number of times. There are 1 to 30 distinct candidates from 2 through 40, and
// target is between 1 and 40. Two combinations differ if some value has a different
// frequency. Ordering is irrelevant.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0039.rs");

struct Solution;

fn check(nums: Vec<i32>, target: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combination_sum(nums, target);
    for group in &mut actual {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0039")]
fn unlimited_reuse() {
    check(vec![2, 3, 6, 7], 7, vec![vec![2, 2, 3], vec![7]]);
    check(
        vec![2, 3, 5],
        8,
        vec![vec![2, 2, 2, 2], vec![2, 3, 3], vec![3, 5]],
    );
    check(vec![3], 9, vec![vec![3, 3, 3]]);
    check(vec![7, 3, 2], 6, vec![vec![2, 2, 2], vec![3, 3]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0039")]
fn no_match_or_exact_match() {
    check(vec![2], 1, vec![]);
    check(vec![4, 6], 7, vec![]);
    check(vec![40], 40, vec![vec![40]]);
}
