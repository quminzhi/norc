// 78. Subsets (Medium)
// https://leetcode.com/problems/subsets/
//
// Return the power set of 1 to 10 distinct integers. Include both the empty set and the
// entire input. Each subset must occur exactly once. Neither the order of the subsets nor the
// order of elements within each subset is significant.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0078.rs");

struct Solution;

fn check(nums: Vec<i32>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::subsets(nums);
    for group in actual.iter_mut().chain(expected.iter_mut()) {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0078")]
fn examples() {
    check(
        vec![1, 2, 3],
        vec![
            vec![],
            vec![1],
            vec![2],
            vec![3],
            vec![1, 2],
            vec![1, 3],
            vec![2, 3],
            vec![1, 2, 3],
        ],
    );
    check(vec![0], vec![vec![], vec![0]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0078")]
fn unsorted_and_negative() {
    check(vec![2, -1], vec![vec![], vec![2], vec![-1], vec![2, -1]]);
    check(
        vec![0, -3, 1],
        vec![
            vec![],
            vec![0],
            vec![-3],
            vec![1],
            vec![0, -3],
            vec![0, 1],
            vec![-3, 1],
            vec![0, -3, 1],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0078")]
fn all_cardinalities() {
    check(
        vec![4, 3, 2, 1],
        vec![
            vec![],
            vec![4],
            vec![3],
            vec![2],
            vec![1],
            vec![4, 3],
            vec![4, 2],
            vec![4, 1],
            vec![3, 2],
            vec![3, 1],
            vec![2, 1],
            vec![4, 3, 2],
            vec![4, 3, 1],
            vec![4, 2, 1],
            vec![3, 2, 1],
            vec![4, 3, 2, 1],
        ],
    );
}
