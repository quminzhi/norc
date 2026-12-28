// 3. Longest Substring Without Repeating Characters
// Idea: Slide the left boundary past the previous occurrence of each incoming character.
// Time: O(n) expected. Space: O(k) for k distinct characters.

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let mut next_start = std::collections::HashMap::new();
        let (mut start, mut best) = (0, 0);
        for (end, ch) in s.chars().enumerate() {
            if let Some(after) = next_start.insert(ch, end + 1) {
                start = start.max(after);
            }
            best = best.max(end + 1 - start);
        }
        best as i32
    }
}
