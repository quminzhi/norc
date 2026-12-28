// 57. Insert Interval
// Idea: Emit earlier intervals, expand the new interval over all overlaps, and append the untouched suffix.
// Time: O(n). Space: O(1) auxiliary.

impl Solution {
    pub fn insert(intervals: Vec<Vec<i32>>, mut new_interval: Vec<i32>) -> Vec<Vec<i32>> {
        let mut answer = Vec::with_capacity(intervals.len() + 1);
        let mut rest = intervals.into_iter().peekable();
        while rest.peek().is_some_and(|iv| iv[1] < new_interval[0]) {
            answer.push(rest.next().unwrap());
        }
        while rest.peek().is_some_and(|iv| iv[0] <= new_interval[1]) {
            let iv = rest.next().unwrap();
            new_interval[0] = new_interval[0].min(iv[0]);
            new_interval[1] = new_interval[1].max(iv[1]);
        }
        answer.push(new_interval);
        answer.extend(rest);
        answer
    }
}
