// 365. Water and Jug Problem (Medium)
// https://leetcode.com/problems/water-and-jug-problem/
//
// Two empty jugs can hold x and y liters respectively. A move fills a jug completely, empties
// it or pours into the other jug until the source is empty or the destination is full. Can
// the two jugs together hold exactly target liters after any number of moves? All three
// quantities are positive integers up to 1,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_measure_water(x: i32, y: i32, target: i32) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0365.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0365")]
fn attainable_and_exact_capacity() {
    assert!(Solution::can_measure_water(3, 5, 4));
    assert!(Solution::can_measure_water(1, 2, 3));
    assert!(Solution::can_measure_water(4, 6, 8));
    assert!(Solution::can_measure_water(6, 6, 6));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0365")]
fn common_factor_or_too_large() {
    assert!(!Solution::can_measure_water(2, 6, 5));
    assert!(!Solution::can_measure_water(3, 5, 9));
    assert!(!Solution::can_measure_water(5, 5, 1));
}
