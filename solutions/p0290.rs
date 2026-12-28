// 290. Word Pattern
// Idea: For each pair compare the last positions of the letter and word. Their histories must
// coincide, including the first encounter.
// Time: O(s + p) expected for word-string length s and pattern length p. Space: O(d) for d
// distinct words.

impl Solution {
    pub fn word_pattern(pattern: String, s: String) -> bool {
        let mut letter_pos = [None; 26];
        let mut word_pos = std::collections::HashMap::new();
        let mut words = s.split_whitespace();
        for (i, b) in pattern.bytes().enumerate() {
            let Some(word) = words.next() else {
                return false;
            };
            if letter_pos[(b - b'a') as usize].replace(i) != word_pos.insert(word, i) {
                return false;
            }
        }
        words.next().is_none()
    }
}
