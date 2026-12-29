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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0364")]
fn greatest_depth_is_global_across_siblings() {
    // Weights for depths 1, 2 and 3 are 3, 2 and 1, even in the shallower branch.
    for x in [-10, 0, 1, 9] {
        let input = vec![
            List(vec![Int(x), Int(4)]),
            Int(3),
            List(vec![List(vec![Int(-7)])]),
        ];
        assert_eq!(Solution::depth_sum_inverse(input), 10 + 2 * x);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0364")]
fn cancelling_deepest_terms_still_determine_the_weights() {
    for depth in [3, 4, 10, 25, 50] {
        let mut inner = List(vec![Int(7), Int(-7)]);
        for _ in 2..depth {
            inner = List(vec![inner]);
        }
        assert_eq!(
            Solution::depth_sum_inverse(vec![Int(-3), inner]),
            -3 * depth
        );
    }
}
