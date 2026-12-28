// 163. Missing Ranges
// Idea: Track the first uncovered number and emit each gap, including a possible final suffix.
// Time: O(n). Space: O(1) beyond output.

impl Solution {
    pub fn find_missing_ranges(nums: Vec<i32>, lower: i32, upper: i32) -> Vec<Vec<i32>> {
        let mut ranges = Vec::new();
        let mut start = lower;
        for value in nums {
            if start < value {
                ranges.push(vec![start, value - 1]);
            }
            start = value + 1;
        }
        if start <= upper {
            ranges.push(vec![start, upper]);
        }
        ranges
    }
}
