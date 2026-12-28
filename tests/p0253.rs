// 253. Meeting Rooms II (Medium)
// https://leetcode.com/problems/meeting-rooms-ii/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// Meetings are half-open intervals [start, end) with start < end. They may arrive unsorted.
// One meeting can start exactly when another ends. Return the minimum number of rooms
// required to accommodate every meeting.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn min_meeting_rooms(intervals: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0253.rs");

struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0253")]
fn room_reuse() {
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![0, 30], vec![5, 10], vec![15, 20]]),
        2
    );
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![7, 10], vec![2, 4]]),
        1
    );
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![2, 3], vec![1, 2], vec![3, 4]]),
        1
    );
    assert_eq!(Solution::min_meeting_rooms(vec![vec![1, 2]]), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0253")]
fn simultaneous_meetings() {
    assert_eq!(Solution::min_meeting_rooms(vec![vec![1, 3], vec![1, 3]]), 2);
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![1, 6], vec![1, 5], vec![2, 4], vec![4, 6]]),
        3
    );
    assert_eq!(
        Solution::min_meeting_rooms(vec![vec![0, 3], vec![1, 2], vec![2, 4], vec![3, 5]]),
        2
    );
}
