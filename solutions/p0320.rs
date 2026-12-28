// 320. Generalized Abbreviation
// Idea: Each bit mask picks the letters to retain. Accumulate skipped positions, flushing
// their count before the next retained letter and at the end.
// Time: O(n * 2^n). Space: O(n) auxiliary, O(n * 2^n) output.

impl Solution {
    pub fn generate_abbreviations(word: String) -> Vec<String> {
        let mut results = Vec::new();
        for mask in 0..1usize << word.len() {
            let mut text = String::new();
            let mut skipped = 0;
            for (i, c) in word.chars().enumerate() {
                if mask & (1 << i) == 0 {
                    skipped += 1;
                    continue;
                }
                if skipped > 0 {
                    text.push_str(&skipped.to_string());
                    skipped = 0;
                }
                text.push(c);
            }
            if skipped > 0 {
                text.push_str(&skipped.to_string());
            }
            results.push(text);
        }
        results
    }
}
