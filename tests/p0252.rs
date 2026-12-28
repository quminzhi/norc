// 252. Meeting Rooms (Easy)
// https://leetcode.com/problems/meeting-rooms/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Meetings are half-open intervals [start, end) with start < end. They may arrive unsorted.
// One meeting can start exactly when another ends. Can one person attend all meetings?

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn can_attend_meetings(intervals: Vec<Vec<i32>>) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0252.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0252")]
fn disjoint_or_touching() {
    assert!(Solution::can_attend_meetings(vec![]));
    assert!(Solution::can_attend_meetings(vec![vec![1, 2]]));
    assert!(Solution::can_attend_meetings(vec![vec![7, 10], vec![2, 4]]));
    assert!(Solution::can_attend_meetings(vec![
        vec![2, 3],
        vec![1, 2],
        vec![3, 4]
    ]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0252")]
fn conflicts() {
    assert!(!Solution::can_attend_meetings(vec![
        vec![0, 30],
        vec![5, 10],
        vec![15, 20]
    ]));
    assert!(!Solution::can_attend_meetings(vec![vec![1, 3], vec![1, 3]]));
    assert!(!Solution::can_attend_meetings(vec![vec![6, 9], vec![1, 7]]));
}
