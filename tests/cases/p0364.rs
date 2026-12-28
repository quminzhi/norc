struct Solution;

#[derive(Debug, PartialEq, Eq)]
pub enum NestedInteger {
    Int(i32),
    List(Vec<NestedInteger>),
}
use NestedInteger::{Int, List};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0364")]
fn mixed_depths() {
    assert_eq!(
        Solution::depth_sum_inverse(vec![
            List(vec![Int(1), Int(1)]),
            Int(2),
            List(vec![Int(1), Int(1)])
        ]),
        8
    );
    assert_eq!(
        Solution::depth_sum_inverse(vec![Int(1), List(vec![Int(4), List(vec![Int(6)])])]),
        17
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0364")]
fn signs_and_zeroes() {
    assert_eq!(
        Solution::depth_sum_inverse(vec![Int(-5), Int(0), Int(7)]),
        2
    );
    assert_eq!(
        Solution::depth_sum_inverse(vec![List(vec![List(vec![Int(-3)])])]),
        -3
    );
    assert_eq!(
        Solution::depth_sum_inverse(vec![Int(4), List(vec![Int(-2)])]),
        6
    );
    assert_eq!(
        Solution::depth_sum_inverse(vec![List(vec![Int(0)]), Int(3)]),
        6
    );
}
