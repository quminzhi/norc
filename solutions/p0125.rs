// 125. Valid Palindrome
// Idea: Filter and lowercase ASCII letters and digits lazily, then compare both directions.
// Time: O(n). Space: O(1).
// Rust focus: Cloning this iterator copies its traversal state while sharing the string bytes.

impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        let letters = s
            .bytes()
            .filter(u8::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase());
        letters.clone().eq(letters.rev())
    }
}
