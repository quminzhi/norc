// 139. Word Break
// Idea: Mark reachable prefix lengths by matching whole words at each reachable start.
// Time: O(n * D), D total dictionary characters. Space: O(n).

impl Solution {
    pub fn word_break(s: String, word_dict: Vec<String>) -> bool {
        let mut reached = vec![false; s.len() + 1];
        reached[0] = true;
        for i in 0..s.len() {
            if !reached[i] {
                continue;
            }
            for word in &word_dict {
                if s[i..].starts_with(word) {
                    reached[i + word.len()] = true;
                }
            }
        }
        reached[s.len()]
    }
}
