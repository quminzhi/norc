// 253. Meeting Rooms II
// Idea: Sweep start and end events in time order. Process departures before arrivals at the
// same instant and record peak occupancy.
// Time: O(n log n). Space: O(n).

impl Solution {
    pub fn min_meeting_rooms(intervals: Vec<Vec<i32>>) -> i32 {
        let mut events = Vec::with_capacity(intervals.len() * 2);
        for interval in intervals {
            events.push((interval[0], 1));
            events.push((interval[1], -1));
        }
        events.sort_unstable();
        let (mut current, mut peak) = (0, 0);
        for (_, delta) in events {
            current += delta;
            peak = peak.max(current);
        }
        peak
    }
}
