// 128. Longest Consecutive Sequence
// Idea: Start counting only at values whose predecessor is absent. Each run is scanned once.
// Time: O(n) expected. Space: O(n).

use std::collections::HashSet;

impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let values: HashSet<_> = nums.into_iter().collect();
        let mut best = 0;
        for &start in &values {
            if values.contains(&(start - 1)) {
                continue;
            }
            let mut end = start + 1;
            while values.contains(&end) {
                end += 1;
            }
            best = best.max(end - start);
        }
        best
    }
}
