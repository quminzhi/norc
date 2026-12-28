// 340. Longest Substring with At Most K Distinct Characters
// Idea: Extend a sliding window and advance a second character iterator until at most k
// distinct characters remain.
// Time: O(n) expected. Space: O(min(n, k + 1)).

impl Solution {
    pub fn length_of_longest_substring_k_distinct(s: String, k: i32) -> i32 {
        let mut counts = std::collections::HashMap::new();
        let mut left = s.chars();
        let (mut width, mut best) = (0, 0);
        for ch in s.chars() {
            *counts.entry(ch).or_insert(0) += 1;
            width += 1;
            while counts.len() > k as usize {
                let c = left.next().unwrap();
                let freq = counts.get_mut(&c).unwrap();
                *freq -= 1;
                if *freq == 0 {
                    counts.remove(&c);
                }
                width -= 1;
            }
            best = best.max(width);
        }
        best
    }
}
