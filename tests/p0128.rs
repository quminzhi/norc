// 128. Longest Consecutive Sequence (Medium)
// https://leetcode.com/problems/longest-consecutive-sequence/
//
// Find the length of the longest run of consecutive integers present in an unsorted array.
// Their positions do not matter. Count each integer only once. An empty array has length
// zero. Use O(n) time for up to 100,000 elements, each between -10^9 and 10^9.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0128.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0128")]
fn unsorted_runs() {
    assert_eq!(Solution::longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
    assert_eq!(
        Solution::longest_consecutive(vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1]),
        9
    );
    assert_eq!(Solution::longest_consecutive(vec![-1, 1, 0, -2, 7]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0128")]
fn duplicates_do_not_extend_runs() {
    assert_eq!(Solution::longest_consecutive(vec![1, 2, 0, 1]), 3);
    assert_eq!(Solution::longest_consecutive(vec![5, 5, 5]), 1);
    assert_eq!(Solution::longest_consecutive(vec![2, 3, 4, 6, 7, 7, 2]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0128")]
fn short_and_widely_spaced_inputs() {
    assert_eq!(Solution::longest_consecutive(vec![]), 0);
    assert_eq!(Solution::longest_consecutive(vec![42]), 1);
    assert_eq!(
        Solution::longest_consecutive(vec![-1000000000, 1000000000]),
        1
    );
}
