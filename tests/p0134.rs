// 134. Gas Station (Medium)
// https://leetcode.com/problems/gas-station/
//
// An empty car with an unlimited fuel tank starts at a station of your choice on a clockwise
// ring. At station i it takes gas[i] units, then spends cost[i] units to reach the next
// station. Fuel must never drop below zero. Return the unique zero-based starting index that
// permits one full circuit, or -1 if impossible. The arrays have equal lengths from 1 to
// 100,000 and entries from 0 to 10,000.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0134.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0134")]
fn wrap_around_the_ring() {
    assert_eq!(
        Solution::can_complete_circuit(vec![1, 2, 3, 4, 5], vec![3, 4, 5, 1, 2]),
        3
    );
    assert_eq!(
        Solution::can_complete_circuit(vec![0, 0, 4], vec![1, 1, 2]),
        2
    );
    assert_eq!(
        Solution::can_complete_circuit(vec![4, 0, 0], vec![1, 2, 1]),
        0
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0134")]
fn not_enough_fuel() {
    assert_eq!(
        Solution::can_complete_circuit(vec![2, 3, 4], vec![3, 4, 3]),
        -1
    );
    assert_eq!(
        Solution::can_complete_circuit(vec![1, 1, 0], vec![0, 2, 1]),
        -1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0134")]
fn one_station() {
    assert_eq!(Solution::can_complete_circuit(vec![0], vec![0]), 0);
    assert_eq!(Solution::can_complete_circuit(vec![3], vec![2]), 0);
    assert_eq!(Solution::can_complete_circuit(vec![2], vec![3]), -1);
}
