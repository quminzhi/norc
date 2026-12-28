// 151. Reverse Words in a String
// Idea: Read whitespace-delimited words backward and insert a single space between them.
// Time: O(n). Space: O(1) excluding output.

impl Solution {
    pub fn reverse_words(s: String) -> String {
        let mut result = String::with_capacity(s.len());
        for word in s.split_ascii_whitespace().rev() {
            if !result.is_empty() {
                result.push(' ');
            }
            result.push_str(word);
        }
        result
    }
}
