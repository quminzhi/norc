// 56. Merge Intervals (Medium)
// https://leetcode.com/problems/merge-intervals/
//
// Merge every overlap in a nonempty collection of closed intervals [start, end]. Input order
// is arbitrary. Intervals that share even one endpoint must merge. Return disjoint intervals
// covering exactly the original points, keeping endpoints in increasing order within each
// pair.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn merge(intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0056.rs");

struct Solution;

fn check(intervals: Vec<Vec<i32>>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::merge(intervals);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0056")]
fn examples() {
    check(
        vec![vec![1, 3], vec![2, 6], vec![8, 10], vec![15, 18]],
        vec![vec![1, 6], vec![8, 10], vec![15, 18]],
    );
    check(vec![vec![1, 4], vec![4, 5]], vec![vec![1, 5]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0056")]
fn unsorted_and_transitive() {
    check(
        vec![vec![5, 7], vec![1, 2], vec![6, 9], vec![2, 5]],
        vec![vec![1, 9]],
    );
    check(
        vec![vec![5, 8], vec![0, 2], vec![3, 4]],
        vec![vec![0, 2], vec![3, 4], vec![5, 8]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0056")]
fn contained_and_zero_width() {
    check(vec![vec![3, 3]], vec![vec![3, 3]]);
    check(
        vec![vec![2, 2], vec![1, 4], vec![1, 4], vec![3, 4]],
        vec![vec![1, 4]],
    );
    check(vec![vec![0, 0], vec![1, 1]], vec![vec![0, 0], vec![1, 1]]);
}
