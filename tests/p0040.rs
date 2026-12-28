// 40. Combination Sum II (Medium)
// https://leetcode.com/problems/combination-sum-ii/
//
// Return every distinct combination of candidate values summing to target. Each input
// position may be used at most once, even though several positions can hold the same value.
// Different orderings of the same values form one combination. Up to 100 candidates lie in
// 1..=50 and target is in 1..=30. Return combinations in any order.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn combination_sum2(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0040.rs");

struct Solution;

fn check(nums: Vec<i32>, target: i32, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::combination_sum2(nums, target);
    for group in &mut actual {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0040")]
fn duplicate_values_distinct_occurrences() {
    check(
        vec![10, 1, 2, 7, 6, 1, 5],
        8,
        vec![vec![1, 1, 6], vec![1, 2, 5], vec![1, 7], vec![2, 6]],
    );
    check(vec![2, 5, 2, 1, 2], 5, vec![vec![1, 2, 2], vec![5]]);
    check(vec![1, 1, 1, 1, 1], 3, vec![vec![1, 1, 1]]);
    check(
        vec![3, 1, 2, 2, 4],
        4,
        vec![vec![1, 3], vec![2, 2], vec![4]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0040")]
fn cannot_reuse_a_position() {
    check(vec![2], 4, vec![]);
    check(vec![1, 2, 5], 4, vec![]);
    check(vec![3, 3], 6, vec![vec![3, 3]]);
    check(vec![30], 30, vec![vec![30]]);
}
