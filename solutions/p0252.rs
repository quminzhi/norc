// 252. Meeting Rooms
// Idea: Sort by start time and compare every consecutive pair. A conflict exists exactly when
// some later start precedes the previous end.
// Time: O(n log n). Space: O(1) auxiliary.

impl Solution {
    pub fn can_attend_meetings(intervals: Vec<Vec<i32>>) -> bool {
        let mut intervals = intervals;
        intervals.sort_unstable_by_key(|meeting| meeting[0]);
        intervals.windows(2).all(|pair| pair[0][1] <= pair[1][0])
    }
}
