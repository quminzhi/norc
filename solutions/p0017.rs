// 17. Letter Combinations of a Phone Number
// Idea: Backtrack over one keypad letter per position, saving complete words.
// Time: O(n * k) for k output words of length n. Space: O(n) auxiliary.

impl Solution {
    pub fn letter_combinations(digits: String) -> Vec<String> {
        const KEYS: [&str; 10] = [
            "", "", "abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz",
        ];
        fn visit(rest: &[u8], word: &mut String, words: &mut Vec<String>) {
            let Some((&digit, suffix)) = rest.split_first() else {
                words.push(word.clone());
                return;
            };
            for ch in KEYS[(digit - b'0') as usize].chars() {
                word.push(ch);
                visit(suffix, word, words);
                word.pop();
            }
        }
        let mut words = Vec::new();
        if !digits.is_empty() {
            visit(digits.as_bytes(), &mut String::new(), &mut words);
        }
        words
    }
}
