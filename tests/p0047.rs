// 47. Permutations II (Medium)
// https://leetcode.com/problems/permutations-ii/
//
// List the distinct arrangements of 1 to 8 integers. Values can repeat. Each arrangement must
// use all occurrences, and swapping two equal entries must not create another copy of the
// same arrangement. Any order of the outer list is valid.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn permute_unique(nums: Vec<i32>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0047.rs");

struct Solution;

fn check(nums: Vec<i32>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::permute_unique(nums);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0047")]
fn duplicate_values() {
    check(
        vec![1, 1, 2],
        vec![vec![1, 1, 2], vec![1, 2, 1], vec![2, 1, 1]],
    );
    check(
        vec![2, 1, 2, 1],
        vec![
            vec![1, 1, 2, 2],
            vec![1, 2, 1, 2],
            vec![1, 2, 2, 1],
            vec![2, 1, 1, 2],
            vec![2, 1, 2, 1],
            vec![2, 2, 1, 1],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0047")]
fn only_one_arrangement() {
    check(vec![0], vec![vec![0]]);
    check(vec![-2, -2, -2], vec![vec![-2, -2, -2]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0047")]
fn mixed_signs_and_unique_values() {
    check(
        vec![0, -1, 0],
        vec![vec![-1, 0, 0], vec![0, -1, 0], vec![0, 0, -1]],
    );
    check(
        vec![3, 1, 2],
        vec![
            vec![1, 2, 3],
            vec![1, 3, 2],
            vec![2, 1, 3],
            vec![2, 3, 1],
            vec![3, 1, 2],
            vec![3, 2, 1],
        ],
    );
}
