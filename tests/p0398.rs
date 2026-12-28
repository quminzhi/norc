// 398. Random Pick Index (Medium)
// https://leetcode.com/problems/random-pick-index/
//
// Build a picker for an array of integers. Given a target known to be present, return one
// zero-based index containing it. Each matching position must have equal probability,
// including repeated calls.

#[cfg(not(feature = "reference"))]
struct Solution {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    fn new(nums: Vec<i32>) -> Self {
        todo!()
    }
    fn pick(&self, target: i32) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0398.rs");

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0398")]
fn unique_positions() {
    let s = Solution::new(vec![1, 2, 3, 3, 3]);
    assert_eq!(s.pick(1), 0);
    assert_eq!(s.pick(2), 1);
    assert_eq!(Solution::new(vec![-1]).pick(-1), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0398")]
fn duplicate_positions() {
    let s = Solution::new(vec![0, -5, 0, -5, 0, 9]);
    for _ in 0..100 {
        assert!([0, 2, 4].contains(&s.pick(0)));
        assert!([1, 3].contains(&s.pick(-5)));
        assert_eq!(s.pick(9), 5);
    }
}
