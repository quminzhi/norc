// 384. Shuffle an Array (Medium)
// https://leetcode.com/problems/shuffle-an-array/
//
// Given a nonempty array of distinct integers, support reset, which returns its initial
// order, and shuffle, which returns any permutation with equal probability. Repeated shuffles
// must never change the result of reset.

#[cfg(not(feature = "reference"))]
struct Solution {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    fn new(nums: Vec<i32>) -> Self {
        todo!()
    }
    fn reset(&self) -> Vec<i32> {
        todo!()
    }
    fn shuffle(&self) -> Vec<i32> {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0384.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0384")]
fn one_element() {
    let s = Solution::new(vec![4]);
    assert_eq!(s.shuffle(), vec![4]);
    assert_eq!(s.reset(), vec![4]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0384")]
fn shuffles_preserve_all_values_and_reset_restores_order() {
    for values in [
        vec![1, 2],
        vec![3, 1, 2],
        vec![9, -5, 2, 7],
        vec![0, -2, -1, 8, 5, 4],
    ] {
        let s = Solution::new(values.clone());
        let mut expected = values.clone();
        expected.sort_unstable();
        assert_eq!(s.reset(), values);
        for _ in 0..24 {
            let mut result = s.shuffle();
            result.sort_unstable();
            assert_eq!(result, expected);
        }
        assert_eq!(s.reset(), values);
        assert_eq!(s.reset(), values);
    }
}
