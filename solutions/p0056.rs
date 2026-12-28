// 56. Merge Intervals
// Idea: Sort by start, then merge into the last output interval whenever endpoints overlap.
// Time: O(n log n). Space: O(log n) auxiliary for sorting.

impl Solution {
    pub fn merge(mut intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        intervals.sort_unstable_by_key(|row| row[0]);
        let mut merged: Vec<Vec<i32>> = Vec::new();
        for interval in intervals {
            if let Some(last) = merged.last_mut() {
                if last[1] >= interval[0] {
                    last[1] = last[1].max(interval[1]);
                    continue;
                }
            }
            merged.push(interval);
        }
        merged
    }
}
