// 339. Nested List Weight Sum (Medium)
// https://leetcode.com/problems/nested-list-weight-sum/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Each item in nested_list is either an integer or another list of items. An integer at the
// top level has depth 1. Each enclosing sublist adds 1 to its depth. Return the sum of all
// integers multiplied by their own depths. Negative values are allowed.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn depth_sum(nested_list: Vec<NestedInteger>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0339.rs");

struct Solution;

#[derive(Debug, PartialEq, Eq)]
pub enum NestedInteger {
    Int(i32),
    List(Vec<NestedInteger>),
}
use NestedInteger::{Int, List};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0339")]
fn mixed_depths() {
    assert_eq!(
        Solution::depth_sum(vec![
            List(vec![Int(1), Int(1)]),
            Int(2),
            List(vec![Int(1), Int(1)])
        ]),
        10
    );
    assert_eq!(
        Solution::depth_sum(vec![Int(1), List(vec![Int(4), List(vec![Int(6)])])]),
        27
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0339")]
fn signs_and_zeroes() {
    assert_eq!(Solution::depth_sum(vec![Int(-5), Int(0), Int(7)]), 2);
    assert_eq!(
        Solution::depth_sum(vec![List(vec![List(vec![Int(-3)])])]),
        -9
    );
    assert_eq!(Solution::depth_sum(vec![Int(4), List(vec![Int(-2)])]), 0);
    assert_eq!(Solution::depth_sum(vec![List(vec![Int(0)]), Int(3)]), 3);
}
