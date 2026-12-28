// 228. Summary Ranges
// Idea: Scan each maximal run of successive values and format its endpoints. Checked addition
// handles the i32 boundary.
// Time: O(n) for fixed-width values. Space: O(1) beyond output.

impl Solution {
    pub fn summary_ranges(nums: Vec<i32>) -> Vec<String> {
        let mut ranges = vec![];
        let mut i = 0;
        while i < nums.len() {
            let start = nums[i];
            while i + 1 < nums.len() && nums[i].checked_add(1) == Some(nums[i + 1]) {
                i += 1;
            }
            let end = nums[i];
            ranges.push(if start == end {
                start.to_string()
            } else {
                format!("{start}->{end}")
            });
            i += 1;
        }
        ranges
    }
}
