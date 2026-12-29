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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0339")]
fn empty_lists_and_sibling_depth_reset() {
    assert_eq!(Solution::depth_sum(vec![List(vec![])]), 0);
    assert_eq!(
        Solution::depth_sum(vec![List(vec![List(vec![])]), Int(9)]),
        9
    );
    assert_eq!(
        Solution::depth_sum(vec![Int(-4), List(vec![Int(2), List(vec![])]), Int(7)]),
        7
    );
    assert_eq!(
        Solution::depth_sum(vec![
            List(vec![Int(2), List(vec![Int(-4)]), Int(5)]),
            Int(-1)
        ]),
        1
    );
    assert_eq!(
        Solution::depth_sum(vec![List(vec![Int(3)]), List(vec![Int(3)])]),
        12
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0339")]
fn each_added_wrapper_increases_only_its_own_weight() {
    for depth in [1, 2, 4, 8, 16, 32] {
        let mut item = Int(-7);
        for _ in 1..depth {
            item = List(vec![item]);
        }
        let input = vec![Int(3), item, Int(11)];
        assert_eq!(Solution::depth_sum(input), 14 - 7 * depth);
    }
}
